// A game can have several lines of play. Each is a path from the start to a leaf
// of the move tree. Paths share the same snapshots up to the move where they fork.
import type { Coin, CPosMove, MoveResult, PositionData } from "../engine/types";
import { isCoinCaptured, isEndOfGame, moveToLine, sameLine } from "./lines";

export type Player = "A" | "B";

export interface Snapshot {
  position: PositionData;
  toMove: Player;
  scores: Record<Player, number>;
  // owners[part][y][x]: who captured each coin, or null if it is uncaptured
  // or was already captured in the starting position
  owners: (Player | null)[][][];
  lastMove: CPosMove | null;
  lastCaptured: Coin[];
  gameOver: boolean;
}

type GameLine = readonly Snapshot[];

export interface GameState {
  lines: readonly GameLine[];
  lineIndex: number;
  cursor: number;
  // Points scored before the starting position, other than for the coins on the board
  // with owners (e.g. for coins dropped when the position was split)
  baseScores: Record<Player, number>;
  // voids[part][y][x]: cells which aren't coins at all, but just fill out a part to a
  // rectangle (e.g. after splitting a position into its components), or null if none
  voids: boolean[][][] | null;
}

// Settings of a game which apply from its starting position onwards
type StartExtras = Pick<GameState, "baseScores" | "voids">;

const NO_EXTRAS: StartExtras = { baseScores: { A: 0, B: 0 }, voids: null };

export type MakeMove = (position: PositionData, move: CPosMove) => MoveResult;

function initialState(start: Snapshot, extras: StartExtras): GameState {
  return { lines: [[start]], lineIndex: 0, cursor: 0, ...extras };
}

export function newGameState(position: PositionData): GameState {
  const owners = position.parts.map((p) => Array.from({ length: p.height }, () => Array<Player | null>(p.width).fill(null)));
  const start: Snapshot = {
    position,
    toMove: "A",
    scores: { A: 0, B: 0 },
    owners,
    lastMove: null,
    lastCaptured: [],
    gameOver: isEndOfGame(position.parts),
  };
  return initialState(start, NO_EXTRAS);
}

export function currentLine(game: GameState): GameLine {
  return game.lines[game.lineIndex];
}

export function current(game: GameState): Snapshot {
  return currentLine(game)[game.cursor];
}

// Two different lines always diverge: extending a line never leaves a shorter copy.
export function firstDifferentMove(a: GameLine, b: GameLine): number {
  return a.findIndex((snapshot, i) => snapshot !== b[i]);
}

// Show the first move that differs, so switching back and forth compares the alternatives.
export function selectLine(game: GameState, lineIndex: number): GameState {
  const line = game.lines[lineIndex];
  if (!line || lineIndex === game.lineIndex) return game;
  return { ...game, lineIndex, cursor: firstDifferentMove(line, currentLine(game)) };
}

function afterMove(before: Snapshot, result: MoveResult): Snapshot {
  const mover = before.toMove;
  const owners = before.owners.map((part) => part.map((row) => row.slice()));
  for (const coin of result.captured) {
    owners[coin.part][coin.y][coin.x] = mover;
  }
  return {
    position: result.position,
    toMove: result.coins_captured > 0 ? mover : other(mover),
    scores: { ...before.scores, [mover]: before.scores[mover] + result.coins_captured },
    owners,
    lastMove: result.move,
    lastCaptured: result.captured,
    gameOver: result.end_of_game,
  };
}

export function playMove(game: GameState, move: CPosMove, makeMove: MakeMove): GameState {
  const before = current(game);
  const result = makeMove(before.position, move);
  const line = currentLine(game);
  const cursor = game.cursor + 1;
  if (cursor < line.length) {
    // Retracing a move keeps the rest of its line. Prefer the selected line when
    // several variations share this move, even if it isn't the oldest one.
    const edge = moveToLine(result.move);
    const follows = (path: GameLine) => {
      const next = path[cursor]?.lastMove;
      return path[game.cursor] === before && next != null && sameLine(moveToLine(next), edge);
    };
    const existing = follows(line) ? game.lineIndex : game.lines.findIndex(follows);
    if (existing !== -1) return { ...game, lineIndex: existing, cursor };
  }

  // Extending a leaf keeps its line number. A new variation gets the next number.
  const lines = game.lines.slice();
  const lineIndex = cursor === line.length ? game.lineIndex : lines.length;
  const next = line.slice(0, cursor);
  next.push(afterMove(before, result));
  lines[lineIndex] = next;
  return { ...game, lines, lineIndex, cursor };
}

export function other(player: Player): Player {
  return player === "A" ? "B" : "A";
}

export function goTo(game: GameState, cursor: number): GameState {
  return { ...game, cursor: Math.max(0, Math.min(currentLine(game).length - 1, cursor)) };
}

export function scoresOf(owners: (Player | null)[][][]): Record<Player, number> {
  const scores = { A: 0, B: 0 };
  for (const owner of owners.flat(2)) {
    if (owner) scores[owner]++;
  }
  return scores;
}

// The owner a captured coin gets when clicked while setting up a starting position
export function nextOwner(owner: Player | null): Player | null {
  return owner === "A" ? "B" : owner === "B" ? null : "A";
}

// A new game starting from a snapshot (e.g. the current position of another game),
// keeping its coin owners, scores and player to move
export function startFrom(snapshot: Snapshot, extras: StartExtras = NO_EXTRAS): GameState {
  const owned = scoresOf(snapshot.owners);
  const scores = { A: extras.baseScores.A + owned.A, B: extras.baseScores.B + owned.B };
  return initialState({ ...snapshot, scores, lastMove: null, lastCaptured: [] }, extras);
}

// A new game starting from the current position of a game
export function startFromCurrent(game: GameState): GameState {
  return startFrom(current(game), { baseScores: game.baseScores, voids: game.voids });
}

// A new game starting from the current position of a game split into its independent
// components (see engine.split), keeping the scores and player to move. Captured coins
// aren't part of the split position, so the scores so far become base scores, and any
// cells without strings are just padding, not coins.
export function startSplit(game: GameState, split: PositionData): GameState {
  const snapshot = current(game);
  const owners = split.parts.map((p) => Array.from({ length: p.height }, () => Array<Player | null>(p.width).fill(null)));
  const voids = split.parts.map((p) => Array.from({ length: p.height }, (_, y) => Array.from({ length: p.width }, (_, x) => isCoinCaptured(p, x, y))));
  return startFrom(
    { ...snapshot, position: split, owners, gameOver: isEndOfGame(split.parts) },
    { baseScores: snapshot.scores, voids: voids.some((part) => part.some((row) => row.some((v) => v))) ? voids : null },
  );
}

// Change the coin owners and/or player to move of the starting position, replaying
// any later moves so their scores and turns stay consistent with it
export function withStart(
  game: GameState,
  start: { owners?: (Player | null)[][][]; toMove?: Player },
  makeMove: MakeMove,
): GameState {
  const initial = startFrom({ ...currentLine(game)[0], ...start }, { baseScores: game.baseScores, voids: game.voids });
  // Replay each move only once, keeping shared prefixes shared.
  const updated = new Map<Snapshot, Snapshot>();
  const lines = game.lines.map((line) => {
    const path = [current(initial)];
    for (let i = 1; i < line.length; i++) {
      const old = line[i];
      let next = updated.get(old);
      if (!next) {
        const before = path[i - 1];
        next = afterMove(before, makeMove(before.position, old.lastMove!));
        updated.set(old, next);
      }
      path.push(next);
    }
    return path;
  });
  return { ...game, lines };
}

// A new game with just one part of the current position of a game, keeping that
// part's coin owners (and so their points) and the player to move
export function isolatePart(game: GameState, part: number): GameState {
  const snapshot = current(game);
  const position = { parts: [snapshot.position.parts[part]] };
  return startFrom(
    { ...snapshot, position, owners: [snapshot.owners[part]], gameOver: isEndOfGame(position.parts) },
    { baseScores: { A: 0, B: 0 }, voids: game.voids ? [game.voids[part]] : null },
  );
}

// The same game started again from its starting position, with the moves made since
// discarded (keeping the starting owners, scores, player to move and voids)
export function restart(game: GameState): GameState {
  return startFrom(currentLine(game)[0], { baseScores: game.baseScores, voids: game.voids });
}

// A sequence of canonical moves, and the coins they capture
export interface CanonicalSequence {
  moves: CPosMove[];
  captured: Coin[];
}

// The canonical moves (given by canonicalMoves) which can be played one after another
// from a position until there are none left. They're all captures, so all by the player
// to move, and all on strings present in the position.
export function canonicalSequence(position: PositionData, canonicalMoves: (position: PositionData) => CPosMove[], makeMove: MakeMove): CanonicalSequence {
  const sequence: CanonicalSequence = { moves: [], captured: [] };
  let current = position;
  for (let i = 0; i < 10000; i++) {
    const moves = canonicalMoves(current);
    if (moves.length === 0) break;
    sequence.moves.push(moves[0]);
    const result = makeMove(current, moves[0]);
    sequence.captured.push(...result.captured);
    if (result.end_of_game) break;
    current = result.position;
  }
  return sequence;
}

// Play the canonical sequence from the current position, each as a separate move in the history
export function playCanonicalMoves(game: GameState, canonicalMoves: (position: PositionData) => CPosMove[], makeMove: MakeMove): GameState {
  return canonicalSequence(current(game).position, canonicalMoves, makeMove).moves.reduce((g, m) => playMove(g, m, makeMove), game);
}
