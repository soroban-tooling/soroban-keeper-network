/**
 * Round processing loop for keeper-bot-v2 (issue #0253, #0261)
 *
 * This module orchestrates the keeper round workflow:
 * 1. Discover candidate tasks from events
 * 2. Pre-check oracle conditions (if any) using cached feeds (issue #665)
 * 3. Evaluate each candidate for profitability and eligibility
 * 4. Rank candidates by expected net profit (descending)
 * 5. Process ranked candidates until round budget exhausted
 * 6. Record outcomes
 *
 * Future phases will extend this with:
 * - Concurrent task processing within a round
 * - Persistent state to prevent double-claiming across restarts
 * - Fee market adaptation and resource budget enforcement
 */

import type {
  CandidateTask,
  ConditionEvaluationOptions,
  EvaluatedCandidate,
  RoundSummary,
  KeeperBotConfig,
  RankedCandidate,
} from "./types.js";
import { rankCandidatesByProfit, selectTopCandidates } from "./ranking.js";
import type { ProfitabilityConfig } from "./profitability.js";
import type {
  OracleConditionEvaluator,
  OracleFeed,
  OracleFeedData,
  OraclePriceThresholdCondition,
} from "./conditions.js";

/**
 * Configuration for oracle condition checking in the round
 */
export interface RoundOracleConfig {
  enabled: boolean;
  readFeedFn?: (feedId: string) => Promise<OracleFeed>;
  simulateFn?: (taskId: bigint) => Promise<boolean>;
}

/**
 * Placeholder for the round processing loop.
 *
 * The actual implementation will:
 * 1. Call a task source (events, indexer, etc.) to discover candidates
 * 2. Fetch full details for each candidate from the contract
 * 3. Pre-check oracle conditions using cached feeds
 * 4. Evaluate profitability using the profitability module
 * 5. Rank by expected net profit
 * 6. Process in rank order, respecting round limits
 *
 * @param _candidates - Discovered candidate tasks
 * @param _config - Keeper bot configuration
 * @param _oracleConfig - Optional oracle condition configuration
 * @returns Summary of the completed round
 */
export async function processRound(
  _candidates: CandidateTask[],
  _config: KeeperBotConfig,
  _oracleConfig?: RoundOracleConfig
): Promise<RoundSummary> {
  // Placeholder implementation for now
  // The actual loop will be implemented as part of the full v2 package
  return {
    processed: 0,
    selected: [],
    skipped: {
      unprofitable: [],
      noExecutor: [],
      pastDeadline: [],
      conditionNotMet: [],
      other: [],
    },
    errors: [],
    totalNetProfit: 0n,
    durationMs: 0,
  };
}

/**
 * Core workflow: evaluate and rank candidates for processing, with optional oracle condition pre-checking.
 *
 * This function encapsulates the candidate evaluation and ranking logic
 * that is independent of how candidates were discovered or how the round
 * results are executed.
 *
 * When oracle condition checking is enabled, tasks with unmet conditions are
 * filtered out before profitability evaluation, saving unnecessary computation
 * and reducing RPC calls.
 *
 * @param candidates - Array of evaluated candidates
 * @param profitabilityConfig - Configuration for profitability calculation
 * @param maxTasksPerRound - Maximum tasks to process in this round
 * @param oracleEvaluator - Optional oracle condition evaluator for pre-checking
 * @returns Object with ranked candidates and unmet oracle conditions for logging
 */
export async function evaluateAndRankCandidates(
  candidates: EvaluatedCandidate[],
  profitabilityConfig: ProfitabilityConfig,
  maxTasksPerRound: number,
  oracleEvaluator?: OracleConditionEvaluator
): Promise<{
  selected: RankedCandidate[];
  skippedByCondition: Array<{ candidate: EvaluatedCandidate; reason: string }>;
}> {
  let evaluationCandidates = candidates;
  const skippedByCondition: Array<{ candidate: EvaluatedCandidate; reason: string }> = [];

  // Step 1: Pre-check oracle conditions if evaluator provided
  if (oracleEvaluator) {
    const { met, unmet } = await oracleEvaluator.evaluateBatch(candidates);
    evaluationCandidates = met;
    skippedByCondition.push(...unmet);
  }

  // Step 2: Rank remaining candidates by expected net profit (descending)
  const ranked = rankCandidatesByProfit(evaluationCandidates, profitabilityConfig);

  // Step 3: Select top N candidates to process in this round
  const selected = selectTopCandidates(ranked, maxTasksPerRound);

  return { selected, skippedByCondition };
}

interface FeedId {
  base: string;
  quote: string;
}

/**
 * Decode an oracle price-threshold condition from candidate calldata.
 * Format: [0x01][feedIdLen][base/quote UTF-8][16-byte BE threshold][1-byte dir][1-byte decimals]
 */
function decodeOraclePriceThresholdCondition(
  calldata: Buffer
): OraclePriceThresholdCondition | undefined {
  if (!calldata || calldata.length < 2 || calldata[0] !== 0x01) {
    return undefined;
  }
  const feedIdLen = calldata[1]!;
  const minLen = 2 + feedIdLen + 16 + 1 + 1;
  if (calldata.length < minLen) {
    return undefined;
  }
  const feedIdStr = calldata.subarray(2, 2 + feedIdLen).toString("utf-8");
  const slashIdx = feedIdStr.indexOf("/");
  if (slashIdx <= 0 || slashIdx === feedIdStr.length - 1) {
    return undefined;
  }
  const base = feedIdStr.slice(0, slashIdx);
  const quote = feedIdStr.slice(slashIdx + 1);

  const thresholdOffset = 2 + feedIdLen;
  const threshold = calldata.readBigInt64BE(thresholdOffset + 8);
  const dirByte = calldata[thresholdOffset + 16];
  const direction: "above" | "below" = dirByte === 0x00 ? "above" : "below";
  const decimals = calldata[thresholdOffset + 17]!;

  return {
    feedId: { base, quote },
    threshold,
    direction,
    decimals,
  };
}

export interface OraclePreCheckResult {
  candidates: EvaluatedCandidate[];
  skippedByOraclePrediction: bigint[];
  cache: {
    getStats: () => { distinctFeeds: number };
  };
}

/**
 * Pre-check oracle price-threshold conditions for candidate tasks using a per-round feed cache.
 */
export async function preCheckOracleConditions(
  candidates: EvaluatedCandidate[],
  readFeedFn: (feedId: FeedId) => Promise<OracleFeedData>,
  options: ConditionEvaluationOptions = {}
): Promise<OraclePreCheckResult> {
  const feedCache = new Map<string, OracleFeedData>();
  const cacheView = {
    getStats: () => ({ distinctFeeds: feedCache.size }),
  };

  if (options.useOraclePrediction === false) {
    return {
      candidates,
      skippedByOraclePrediction: [],
      cache: cacheView,
    };
  }

  const fallbackToSimulation = options.fallbackToSimulation ?? true;
  const updatedCandidates: EvaluatedCandidate[] = [];
  const skippedByOraclePrediction: bigint[] = [];

  for (const candidate of candidates) {
    const decoded = decodeOraclePriceThresholdCondition(candidate.calldata);
    if (!decoded) {
      updatedCandidates.push(candidate);
      continue;
    }

    const cacheKey = `${decoded.feedId.base}/${decoded.feedId.quote}`;
    let feedData = feedCache.get(cacheKey);
    if (!feedData) {
      try {
        feedData = await readFeedFn(decoded.feedId);
        feedCache.set(cacheKey, feedData);
      } catch {
        if (fallbackToSimulation) {
          updatedCandidates.push(candidate);
        } else {
          skippedByOraclePrediction.push(candidate.taskId);
          updatedCandidates.push({
            ...candidate,
            condition: {
              ...candidate.condition,
              prediction: {
                claimable: false,
                method: "oracle_feed",
                timestamp: Math.floor(Date.now() / 1000),
              },
              skipped_simulation: true,
            },
          });
        }
        continue;
      }
    }

    const claimable =
      decoded.direction === "above"
        ? feedData.price >= decoded.threshold
        : feedData.price <= decoded.threshold;

    if (!claimable) {
      skippedByOraclePrediction.push(candidate.taskId);
    }

    updatedCandidates.push({
      ...candidate,
      condition: {
        ...candidate.condition,
        prediction: {
          claimable,
          method: "oracle_feed",
          timestamp: feedData.timestamp,
        },
        skipped_simulation: true,
      },
    });
  }

  return {
    candidates: updatedCandidates,
    skippedByOraclePrediction,
    cache: cacheView,
  };
}

/**
 * Filter out candidates whose off-chain oracle prediction determined they are not claimable.
 * Candidates without an oracle prediction are preserved (they fall back to simulation).
 */
export function filterByOraclePrediction(
  candidates: EvaluatedCandidate[]
): EvaluatedCandidate[] {
  return candidates.filter((c) => c.condition?.prediction?.claimable !== false);
}
