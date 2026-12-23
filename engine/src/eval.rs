/*
    Copyright 2017-2020, 2026 Andrew Medworth <github@medworth.org.uk>

    This file is part of Dots-and-Boxes Engine.

    Dots-and-Boxes Engine is free software: you can redistribute it and/or modify
    it under the terms of the GNU Affero General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    Dots-and-Boxes Engine is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU Affero General Public License for more details.

    You should have received a copy of the GNU Affero General Public License
    along with Dots-and-Boxes Engine.  If not, see <http://www.gnu.org/licenses/>.
*/
use crate::cache::{self, Cache, CacheValue};
use crate::game::{CPosMove, CompoundPosition, Move, Position, Side, SimplePosition};
use crate::nimstring::{self, NimstringPosition};
use std::cmp;
use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;

pub trait EvaluablePosition<M>: NimstringPosition<M> {
    // Given a loony position and the capture, find the corresponding double-dealing move.
    // Behaviour on a non-loony position is undefined.
    fn find_ddeal_move(&self, m: M) -> M;

    // Whether captures alone can take every remaining coin, ending the game. (Capturing only
    // makes other coins easier to capture, so the order the captures are made in doesn't matter.)
    fn can_capture_all(&self) -> bool;

    // How soon the search should try a move which captures nothing: lower is sooner. Trying
    // the moves likeliest to be best first narrows the search window soonest, so the rest
    // need less work. This affects only the speed of the search, never its result.
    fn move_priority(&self, m: M) -> usize;
}

impl EvaluablePosition<Move> for SimplePosition {
    fn find_ddeal_move(self: &SimplePosition, capture: Move) -> Move {
        // (capture.x, capture.y) might be the valency-1 coin or the valency-2 one
        let (v2_x, v2_y, excl_side) = if self.valency(capture.x, capture.y) == 1 {
            let (x, y) = self.offset(capture.x, capture.y, capture.side).unwrap();
            (x, y, capture.side.opposite())
        } else {
            (capture.x, capture.y, capture.side)
        };

        if self.valency(v2_x, v2_y) != 2 {
            panic!("Expected ({},{}) to have valency 2, found {} in {}", v2_x, v2_y, self.valency(v2_x, v2_y), self);
        }

        for s in Side::all_except(excl_side) {
            if self.is_legal_move(Move { x: v2_x, y: v2_y, side: s }) {
                return Move { x: v2_x, y: v2_y, side: s };
            }
        }

        panic!("Could not find double-dealing move corresponding to {} in {}", capture, self);
    }

    fn can_capture_all(self: &SimplePosition) -> bool {
        // Simulate the captures on the coins' valencies rather than making them, starting from
        // the coins capturable now. Capturing a coin cuts its last string, which reduces the
        // valency of the coin at its far end, if any, making that coin capturable at valency 1
        // (or capturing it too, at valency 0).
        let mut valency = vec![0; self.width() * self.height()];
        let mut capturable = Vec::new();
        for x in 0..self.width() {
            for y in 0..self.height() {
                let v = self.valency(x, y);
                valency[self.coin_index(x, y)] = v;
                if v == 1 {
                    capturable.push((x, y));
                }
            }
        }
        let mut captured: Vec<bool> = valency.iter().map(|&v| v == 0).collect();
        while let Some((x, y)) = capturable.pop() {
            if captured[self.coin_index(x, y)] {
                // Captured along with a neighbour
                continue;
            }
            // The coin's last string is the one whose far end, if any, hasn't been captured
            // (capturing a coin cuts all its strings)
            let far_end = Side::ALL
                .into_iter()
                .filter(|&s| self.is_legal_move(Move { x: x, y: y, side: s }))
                .map(|s| self.offset(x, y, s))
                .find(|&far| far.map_or(true, |(fx, fy)| !captured[self.coin_index(fx, fy)]))
                .expect("Capturable coin should have a string left");
            captured[self.coin_index(x, y)] = true;
            if let Some((fx, fy)) = far_end {
                let f = self.coin_index(fx, fy);
                valency[f] -= 1;
                match valency[f] {
                    0 => captured[f] = true,
                    1 => capturable.push((fx, fy)),
                    _ => (),
                }
            }
        }
        captured.iter().all(|&c| c)
    }

    // Moves which offer the opponent a coin (by leaving it with one string) come last, as
    // they are usually bad. Otherwise, moves nearest the centre of the board come first:
    // Barker and Korf ("Solving Dots-And-Boxes", AAAI 2012) found this simple ordering
    // made their search many times faster on empty boards.
    fn move_priority(self: &SimplePosition, m: Move) -> usize {
        // The string's midpoint, in units of half a coin from the board's top left corner
        let (mx, my) = match m.side {
            Side::Top => (2 * m.x + 1, 2 * m.y),
            Side::Bottom => (2 * m.x + 1, 2 * m.y + 2),
            Side::Left => (2 * m.x, 2 * m.y + 1),
            Side::Right => (2 * m.x + 2, 2 * m.y + 1),
        };
        let centre_distance = mx.abs_diff(self.width()) + my.abs_diff(self.height());
        let offers_coin = self.valency(m.x, m.y) == 2
            || self.offset(m.x, m.y, m.side).is_some_and(|(nx, ny)| self.valency(nx, ny) == 2);
        if offers_coin { centre_distance + 2 * (self.width() + self.height()) + 1 } else { centre_distance }
    }
}

impl EvaluablePosition<CPosMove> for CompoundPosition {
    fn find_ddeal_move(self: &CompoundPosition, capture: CPosMove) -> CPosMove {
        CPosMove { part: capture.part, m: self.parts[capture.part].find_ddeal_move(capture.m) }
    }

    fn can_capture_all(self: &CompoundPosition) -> bool {
        self.parts.iter().all(|p| p.can_capture_all())
    }

    fn move_priority(self: &CompoundPosition, m: CPosMove) -> usize {
        self.parts[m.part].move_priority(m.m)
    }
}

// Values are relative to the player to move, and searches are given a window (alpha, beta):
// a value at or below alpha, or at or above beta, needn't be found exactly, since the player
// (or the opponent) already has a better alternative elsewhere. So a search may find only a
// bound on a position's value, which is enough when it is outside a later window.
//
// What the cache records about a position: the best lower and upper bounds found on its value
// (equal once the value is known exactly), the best move found, and how much work finding
// them took (see cache::work_class). Keeping both bounds, rather than one value and whether
// it is exact or a bound, pays in this game: the same position is often reached with either
// player to move, and so with very different windows (Barker and Korf, "Solving
// Dots-And-Boxes", AAAI 2012).
//
// Entries are kept small (8 bytes), since the size of the cache is what limits the evaluation
// of large positions: the move is in the compact form of Position::to_canonical_move, and
// the bounds in a byte each, so positions with too many coins for that aren't cached (they
// are far too large to evaluate anyway).
#[derive(Clone, Copy)]
struct CachedEvaluation {
    lower: i8,
    upper: i8,
    work: u8,
    best_move: u32,
}

const MAX_CACHED_COINS: isize = i8::MAX as isize;

impl CacheValue for CachedEvaluation {
    fn work_class(&self) -> u8 {
        self.work
    }
}

// Greater than the absolute value of any position, so the window (-INFINITY, INFINITY) gives
// exact values, and shifting it by the coins captured doesn't overflow (even where isize is
// only 32 bits wide, as in WebAssembly)
const INFINITY: isize = isize::MAX / 2;

// The state of an evaluation: the cache of position values, and a limit on the number of
// values added to it (see Cache::added), beyond which the evaluation is abandoned (aborted).
// Once aborted, the search unwinds without caching anything more, so every cached value (or
// bound) is still correct.
struct Search<'a> {
    cache: &'a mut Cache<CachedEvaluation>,
    limit: u64,
    aborted: bool,
}

impl<'a> Search<'a> {
    fn new(cache: &'a mut Cache<CachedEvaluation>, max_new: usize) -> Search<'a> {
        let limit = cache.added().saturating_add(max_new as u64);
        Search { cache: cache, limit: limit, aborted: false }
    }
}

// Evaluate a position given a (non-empty) set of moves to consider, and the window (alpha,
// beta). The result is exact if it is strictly inside the window; otherwise it is an upper
// bound (at or below alpha) or a lower bound (at or above beta) on the value.
fn eval_moves<M, P>(pos: &mut P, moves: &Vec<M>, mut alpha: isize, beta: isize, search: &mut Search) -> (isize, M)
where
    M: Copy + PartialEq,
    P: EvaluablePosition<M>,
{
    let mut value = -INFINITY;
    let mut best_move = moves[0];
    for &m in moves {
        let sub_val = eval_move(pos, m, alpha, beta, search);
        if search.aborted {
            break;
        }
        if sub_val > value {
            value = sub_val;
            best_move = m;
        }
        alpha = cmp::max(alpha, sub_val);
        if alpha >= beta {
            break;
        }
    }
    (value, best_move)
}

// Evaluate a single move within the window (alpha, beta): the coins it captures, plus or
// minus the value of the resulting position depending on whether the same player moves again
fn eval_move<M, P>(pos: &mut P, m: M, alpha: isize, beta: isize, search: &mut Search) -> isize
where
    M: Copy + PartialEq,
    P: EvaluablePosition<M>,
{
    let captures = pos.make_move(m).coins_captured as isize;
    let value = if captures > 0 {
        captures + eval_cache(pos, alpha - captures, beta - captures, search).0
    } else {
        -eval_cache(pos, -beta, -alpha, search).0
    };
    pos.undo_move(m);
    value
}

// A canonical capture is one which can be made without loss, so there's no need to consider
// alternatives. In a position which isn't loony, any capture is canonical (taking a free coin
// never costs anything); in a loony position, a capture is canonical if the position stays
// loony (so it doesn't affect the option of double-dealing), or if after it every remaining
// coin can be captured (so there's nothing left to gain by double-dealing, e.g. when taking
// the last chain of the game).
//
// Captures only make other coins easier to capture, so every coin can be captured after one
// capture iff it can before it. So that condition is checked on the position itself, at most
// once per position, and only if a capture fails the cheaper conditions.
//
// This returns all the canonical captures available in a position.
pub fn canonical_moves<M, P>(pos: &P) -> Vec<M>
where
    M: Copy,
    P: EvaluablePosition<M> + Clone,
{
    let mut pos = pos.clone();
    let captures: Vec<M> = pos.legal_moves().into_iter().filter(|&m| pos.would_capture(m) > 0).collect();
    if !pos.is_loony() {
        return captures;
    }
    let keeping_loony: Vec<M> = captures.iter().copied().filter(|&m| nimstring::would_be_loony(&mut pos, m)).collect();
    if keeping_loony.len() < captures.len() && pos.can_capture_all() {
        return captures;
    }
    keeping_loony
}

// Determine what moves deserve consideration in a given position, and whether the player
// to move has the choice of capturing everything on offer or double-dealing (as in a loony
// position where neither is known to be best without searching)
fn moves_to_consider<M, P>(pos: &mut P) -> (Vec<M>, bool)
where
    M: Copy + PartialEq,
    P: EvaluablePosition<M>,
{
    let captures = pos.captures();
    let Some(&capture) = captures.first() else {
        // A position with no captures can't be loony
        let mut moves = pos.distinct_moves();
        moves.sort_by_cached_key(|&m| pos.move_priority(m));
        return (moves, false);
    };

    // If there are any canonical captures, just go ahead and make one
    if !pos.is_loony() {
        return (vec![capture], false);
    }
    if let Some(m) = captures.iter().copied().find(|&m| nimstring::would_be_loony(pos, m)) {
        return (vec![m], false);
    }
    if pos.can_capture_all() {
        return (vec![capture], false);
    }

    // Consider only capturing all and double-dealing in the loony case
    // TODO: Use other canonical play results to further reduce the set of moves considered
    let ddeal_move = pos.find_ddeal_move(capture);
    (vec![capture, ddeal_move], true)
}

// Evaluate a position within the window (alpha, beta) (see eval_moves), using the cache
fn eval_cache<M, P>(pos: &mut P, mut alpha: isize, mut beta: isize, search: &mut Search) -> (isize, Option<M>)
where
    M: Copy + PartialEq,
    P: EvaluablePosition<M>,
{
    // A position with a canonical capture (one which can be made without loss) is worth
    // that capture plus the position after it, so it has no need of a cache entry of its
    // own: the cache is kept for positions where there is something to decide. That leaves
    // room for several times as many of those, which matters most when the cache is full.
    let mut moves_found = None;
    if pos.has_captures() {
        let (moves, capture_or_ddeal) = moves_to_consider(pos);
        if !capture_or_ddeal {
            let m = moves[0];
            return (eval_move(pos, m, alpha, beta, search), Some(m));
        }
        moves_found = Some(moves);
    }

    // The players share the remaining coins between them, so the value (the difference
    // between their shares) is no more than the number of coins either way, and is odd or
    // even as that number is.
    let coins = pos.uncaptured_coins() as isize;
    let same_parity = |v: isize| (v - coins) % 2 == 0;
    let mut lower = -coins;
    let mut upper = coins;
    let mut cached_move = None;
    // Positions which are the same up to symmetry have the same value, so share an entry
    let key = pos.canonical_hash();
    if let Some(e) = search.cache.get(key) {
        lower = e.lower as isize;
        upper = e.upper as isize;
        cached_move = pos.from_canonical_move(e.best_move);
    }
    if lower >= beta || lower == upper {
        return (lower, cached_move);
    }
    if upper <= alpha {
        return (upper, cached_move);
    }
    // Narrow the window to the values still possible. A value above alpha is at least the
    // next possible value above it, so alpha can be raised to just below that, and likewise
    // beta lowered, so long as alpha stays below beta.
    alpha = cmp::max(alpha, lower - 1);
    beta = cmp::min(beta, upper + 1);
    if same_parity(alpha) && alpha + 1 < beta {
        alpha += 1;
    }
    if same_parity(beta) && beta - 1 > alpha {
        beta -= 1;
    }
    debug_assert!(alpha < beta);

    let capture_or_ddeal = moves_found.is_some();
    let mut moves = match moves_found {
        Some(moves) => moves,
        None => moves_to_consider(pos).0,
    };
    if moves.is_empty() {
        return (0, None);
    }
    if capture_or_ddeal {
        // The player to move in a loony position can take at least half the coins left
        // (Berlekamp, "The Dots and Boxes Game", ch. 2): if capturing everything on offer
        // and then moving in the rest of the position would net less than that, then
        // double-dealing, which leaves the opponent to move in the rest instead, nets more.
        // So the value is at least 0, or 1 if the number of coins is odd. That may be
        // enough for the window; if not, at least no move need be shown to do worse. (The
        // bound isn't cached, since no best move is known for it.)
        let at_least = coins % 2;
        if at_least >= beta {
            return (at_least, Some(moves[0]));
        }
        alpha = cmp::max(alpha, at_least - 1);
    }
    if search.cache.added() >= search.limit {
        search.aborted = true;
        return (0, None);
    }
    // The best move found by an earlier search of this position is likely to be good, and
    // trying good moves first narrows the window soonest
    if let Some(i) = cached_move.and_then(|cm| moves.iter().position(|&m| m == cm)) {
        moves.swap(0, i);
    }
    let added_before = search.cache.added();
    let (value, mut best_move) = eval_moves(pos, &moves, alpha, beta, search);
    if search.aborted {
        return (0, None);
    }
    if value <= alpha {
        // No move was shown to reach alpha, so the search says nothing about which is best
        upper = cmp::min(upper, value);
        best_move = cached_move.unwrap_or(best_move);
    } else if value >= beta {
        lower = cmp::max(lower, value);
    } else {
        lower = value;
        upper = value;
    }
    debug_assert!(lower <= upper && same_parity(lower) && same_parity(upper));
    let work = cache::work_class(search.cache.added() - added_before + 1);
    if coins <= MAX_CACHED_COINS {
        search.cache.insert(
            key,
            CachedEvaluation {
                lower: lower as i8,
                upper: upper as i8,
                work: work,
                best_move: pos.to_canonical_move(best_move),
            },
        );
    }
    (if value <= alpha { upper } else { lower }, Some(best_move))
}

// Evaluate a position exactly. Rather than one search with a wide window, this makes a
// series of searches with the narrowest possible windows, each asking only whether the value
// is at least some guess, and each starting from the answer to the last (the MTD(f)
// algorithm of Plaat et al.): the narrow windows cut off far more of each search, and the
// cache means little is searched twice.
fn eval_root<M, P>(pos: &mut P, search: &mut Search) -> (isize, Option<M>)
where
    M: Copy + PartialEq,
    P: EvaluablePosition<M>,
{
    let coins = pos.uncaptured_coins() as isize;
    let (mut lower, mut upper) = (-coins, coins);
    // Most positions reached in play are close to level
    let mut guess = coins % 2;
    while lower < upper {
        let beta = if guess == lower { guess + 1 } else { guess };
        let (value, _) = eval_cache(pos, beta - 1, beta, search);
        if search.aborted {
            return (0, None);
        }
        if value < beta {
            upper = value;
        } else {
            lower = value;
        }
        guess = value;
    }
    // The value is now cached (unless the cache was too full to keep it), with its move
    eval_cache(pos, -INFINITY, INFINITY, search)
}

// An evaluator which keeps the values of the positions it has evaluated, so that later
// evaluations can reuse them: for example, as a game goes on, most of the positions
// reachable from the next position were already explored when evaluating the previous one.
// The value of a position depends only on the position, so the cache never goes stale.
pub struct Evaluator<M> {
    cache: Cache<CachedEvaluation>,
    // The cache holds moves in a compact form, not as values of the move type
    moves: PhantomData<M>,
}

impl<M: Copy + PartialEq> Evaluator<M> {
    pub fn new() -> Evaluator<M> {
        Evaluator { cache: Cache::unbounded(), moves: PhantomData }
    }

    // An evaluator caching the values of at most max_cached positions (see Cache::new). When
    // full, it forgets the values cheapest to calculate again, so evaluations still complete
    // however many positions they need, but take longer if they need many more than this.
    pub fn with_max_cached(max_cached: usize) -> Evaluator<M> {
        Evaluator { cache: Cache::new(max_cached), moves: PhantomData }
    }

    // Number of positions whose values are cached
    pub fn cached_positions(&self) -> usize {
        self.cache.len()
    }

    // Number of positions evaluated (and cached) since the evaluator was created, including
    // any evaluated again after being forgotten, e.g. to show the progress of an evaluation
    pub fn positions_evaluated(&self) -> u64 {
        self.cache.added()
    }

    // Most positions whose values are cached (see with_max_cached)
    pub fn max_cached(&self) -> usize {
        self.cache.max_len()
    }

    // Number of positions whose values have been forgotten to make room for others, since
    // the evaluator was created
    pub fn positions_forgotten(&self) -> u64 {
        self.cache.forgotten()
    }

    // Forget all cached values, freeing their memory
    pub fn clear(&mut self) {
        self.cache.clear();
    }

    // Calculate the value function of a given position and a move which achieves that value
    pub fn eval<P>(&mut self, pos: &P) -> (isize, Option<M>)
    where
        P: EvaluablePosition<M> + Clone,
    {
        let mut pos = pos.clone();
        pos.track_symmetries();
        let mut search = Search::new(&mut self.cache, usize::MAX);
        eval_root(&mut pos, &mut search)
    }

    // Calculate the value function of a given position, along with the value achieved by
    // each legal move (i.e. the net number of coins the player to move gains from the rest
    // of the game by making that move, assuming optimal play thereafter).
    pub fn eval_with_moves<P>(&mut self, pos: &P) -> (isize, HashMap<M, isize>)
    where
        M: Hash + Eq,
        P: EvaluablePosition<M> + Clone,
    {
        self.eval_with_moves_limited(pos, usize::MAX).unwrap()
    }

    // As eval_with_moves, but giving up (returning None) if it would need to evaluate more
    // than max_new positions which aren't already cached: i.e. evaluate it only if that's
    // cheap. The values of positions evaluated before giving up stay cached.
    pub fn eval_with_moves_limited<P>(&mut self, pos: &P, max_new: usize) -> Option<(isize, HashMap<M, isize>)>
    where
        M: Hash + Eq,
        P: EvaluablePosition<M> + Clone,
    {
        let mut pos = pos.clone();
        pos.track_symmetries();
        let mut search = Search::new(&mut self.cache, max_new);
        let (value, _) = eval_root(&mut pos, &mut search);
        let mut per_move = HashMap::new();
        for m in pos.legal_moves() {
            if search.aborted {
                break;
            }
            per_move.insert(m, eval_move(&mut pos, m, -INFINITY, INFINITY, &mut search));
        }
        if search.aborted { None } else { Some((value, per_move)) }
    }
}

// Calculate the value function of a given position and a move which achieves that value
pub fn eval<M, P>(pos: &P) -> (isize, Option<M>)
where
    M: Copy + PartialEq,
    P: EvaluablePosition<M> + Clone,
{
    Evaluator::new().eval(pos)
}

// Calculate the value function of a given position, along with the value achieved by
// each legal move (see Evaluator::eval_with_moves).
pub fn eval_with_moves<M, P>(pos: &P) -> (isize, HashMap<M, isize>)
where
    M: Copy + Hash + Eq,
    P: EvaluablePosition<M> + Clone,
{
    Evaluator::new().eval_with_moves(pos)
}

#[cfg(test)]
mod test {
    use crate::eval::*;
    use crate::examples::*;

    use rand::rngs::StdRng;
    use rand::seq::SliceRandom;
    use rand::{RngExt, SeedableRng};
    use std::cmp;
    use std::time::Instant;

    #[test]
    fn cache_shared_with_and_without_symmetries() {
        // Searches from a symmetric position take account of symmetry in their cache keys and
        // those from other positions don't, but they can share a cache: evaluating each
        // position of a game in turn, forwards and then backwards, with the same evaluator
        // gives the same results as a fresh evaluator would
        let mut r: StdRng = SeedableRng::from_seed([11; 32]);
        for (width, height) in [(2, 2), (2, 3), (3, 3)] {
            let mut pos = SimplePosition::new_game(width, height);
            let mut game = vec![pos.clone()];
            while !pos.is_end_of_game() {
                let moves = pos.legal_moves();
                pos.make_move(moves[r.random_range(0..moves.len())]);
                game.push(pos.clone());
            }
            let mut evaluator = Evaluator::new();
            for pos in game.iter().chain(game.iter().rev()) {
                assert_eq!(eval_with_moves(pos), evaluator.eval_with_moves(pos), "{}", pos);
            }
        }
    }

    #[test]
    fn eval_chain() {
        for i in 1..10 {
            let mut chain = make_chain(i);
            let (val, _) = eval(&chain);
            let expected_val = -(i as isize);
            assert_eq!(expected_val, val, "Closed {}-chain", i);
            chain.make_move(Move { x: 0, y: 0, side: Side::Left });
            let (val, best_move) = eval(&chain);
            assert_eq!(-expected_val, val, "Opened {}-chain", i);
            assert!(chain.moves_equivalent(best_move.unwrap(), Move { x: 0, y: 0, side: Side::Right }));
        }
    }

    #[test]
    fn eval_double_chain() {
        let (val, _) = eval(&double_chain(1));
        assert_eq!(0, val);
        for i in 2..10 {
            let mut pos = double_chain(i);
            let (val, _) = eval(&pos);
            let expected_val = 4 - 2 * (i as isize);
            assert_eq!(expected_val, val, "Evaluation of double chain length {}", i);
            pos.make_move(Move { x: 0, y: 0, side: Side::Left });
            let (val, best_move) = eval(&pos);
            assert_eq!(-expected_val, val, "Evaluation of opened double chain length {}", i);
            assert!(pos.moves_equivalent(best_move.unwrap(), Move { x: 0, y: 0, side: Side::Right }));
        }
    }

    #[test]
    fn eval_multi_chains() {
        let mut pos = multi_chains(3, 4);

        let (val, _) = eval(&pos);
        assert_eq!(-2, val);
        pos.make_move(Move { x: 0, y: 0, side: Side::Left });

        let (val, best_move) = eval(&pos);
        assert_eq!(2, val);
        assert!(pos.moves_equivalent(best_move.unwrap(), Move { x: 0, y: 0, side: Side::Right }));
        pos.make_move(Move { x: 0, y: 0, side: Side::Right });

        let (val, best_move) = eval(&pos);
        assert_eq!(1, val);
        assert!(pos.moves_equivalent(best_move.unwrap(), Move { x: 1, y: 0, side: Side::Right }));
        pos.make_move(Move { x: 1, y: 0, side: Side::Right });

        let (val, best_move) = eval(&pos);
        assert_eq!(0, val);
        assert!(pos.moves_equivalent(best_move.unwrap(), Move { x: 2, y: 0, side: Side::Right }));
        pos.make_move(Move { x: 2, y: 0, side: Side::Right });

        let (val, _) = eval(&pos);
        assert_eq!(-1, val);
    }

    #[test]
    fn eval_double_loop() {
        for i in 2..8 {
            let mut pos = double_loop(i);
            let (val, _) = eval(&pos);
            let expected_val = 8 - 4 * (i as isize);
            assert_eq!(expected_val, val, "Evaluation of double loop width {}", i);
            pos.make_move(Move { x: 0, y: 0, side: Side::Right });
            let (val, _) = eval(&pos);
            assert_eq!(-expected_val, val, "Evaluation of opened double loop width {}", i);
        }
    }

    #[test]
    fn eval_ex3p1() {
        let mut pos = ex3p1();
        let (val, best_move) = eval(&pos);
        let best_move = best_move.unwrap();
        assert_eq!(3, val);
        assert!(pos.moves_equivalent(best_move, Move { x: 2, y: 1, side: Side::Bottom }));

        pos.make_move(Move { x: 2, y: 1, side: Side::Bottom });
        let (val, best_move) = eval(&pos);
        let best_move = best_move.unwrap();
        assert_eq!(-3, val);
        // Several moves are equally good here, so check the one chosen is among them
        let (_, per_move) = eval_with_moves(&pos);
        assert_eq!(-3, per_move[&best_move]);
        assert_eq!(-3, per_move[&Move { x: 0, y: 0, side: Side::Bottom }]);

        pos.make_move(Move { x: 0, y: 0, side: Side::Bottom });
        let (val, _) = eval(&pos);
        assert_eq!(3, val);

        pos.undo_move(Move { x: 0, y: 0, side: Side::Bottom });
        pos.make_move(Move { x: 0, y: 2, side: Side::Left });
        let (val, _) = eval(&pos);
        assert_eq!(5, val);
    }

    #[test]
    fn eval_ex3p12() {
        let mut pos = ex3p12();
        let (val, best_move) = eval(&pos);
        let best_move = best_move.unwrap();
        let expected_val = 9;
        assert_eq!(expected_val, val);
        assert!(pos.moves_equivalent(best_move, Move { x: 4, y: 0, side: Side::Bottom }));

        pos.make_move(Move { x: 4, y: 0, side: Side::Bottom });
        let (val, _) = eval(&pos);
        assert_eq!(-expected_val, val);
    }

    #[derive(Debug)]
    struct OLMTCase {
        i: usize,
        k: usize,
        exp_val: isize,
        taking_optimal: bool,
        ddeal_optimal: bool,
    }

    impl OLMTCase {
        fn new(i: usize, k: usize, exp_val: isize, taking_optimal: bool, ddeal_optimal: bool) -> OLMTCase {
            OLMTCase { i: i, k: k, exp_val: exp_val, taking_optimal: taking_optimal, ddeal_optimal: ddeal_optimal }
        }
    }

    #[test]
    fn eval_one_long_multi_three() {
        // Check the P_{i,4} table from the paper
        let cases = vec![
            OLMTCase::new(0, 4, -4, true, false),
            OLMTCase::new(1, 4, -3, false, true),
            OLMTCase::new(2, 4, -2, false, true),
            OLMTCase::new(3, 4, -1, true, true),
            OLMTCase::new(4, 4, -2, true, false),
            OLMTCase::new(5, 4, -1, true, true),
            OLMTCase::new(6, 4, -2, true, false),
            OLMTCase::new(7, 4, -1, true, true),
            OLMTCase::new(8, 4, -2, true, false),
        ];

        for case in cases.iter() {
            let mut pos = one_long_multi_three(case.i, case.k);
            let (val, _) = eval(&pos);
            assert_eq!(case.exp_val, val, "{:?}", case);

            let part = if case.i == 0 { 0 } else { 1 };
            let open = CPosMove::new(part, 0, 0, Side::Left);
            pos.make_move(open);
            // Once the first chain is opened, capturing the first coin
            // is the only move to consider
            assert_eq!(1, moves_to_consider(&mut pos).0.len());
            let (val, best_move) = eval(&pos);
            assert_eq!(-case.exp_val, val, "{:?}", case);
            assert_eq!(1, pos.make_move(best_move.unwrap()).coins_captured);

            let (val, best_move) = eval(&pos);
            if case.i > 0 {
                assert_eq!(2, moves_to_consider(&mut pos).0.len());
            }
            assert_eq!(-case.exp_val - 1, val, "{:?}", case);

            let mut ok_moves: Vec<CPosMove> = Vec::with_capacity(2);
            if case.taking_optimal {
                ok_moves.push(CPosMove::new(part, 1, 0, Side::Right));
            }
            if case.ddeal_optimal {
                ok_moves.push(CPosMove::new(part, 2, 0, Side::Right));
            }
            assert!(
                ok_moves.iter().any(|&m| pos.moves_equivalent(m, best_move.unwrap())),
                "{:?} {:?} {}",
                case,
                ok_moves,
                best_move.unwrap()
            );
        }
    }

    #[test]
    fn multiple_loony_parts() {
        let mut pos = CompoundPosition::new(vec![make_chain(2), make_chain(2)]);
        pos.make_move(CPosMove::new(0, 0, 0, Side::Left));
        pos.make_move(CPosMove::new(1, 0, 0, Side::Left));
        assert_eq!(1, moves_to_consider(&mut pos).0.len());
    }

    // For use in generative tests
    fn make_random_pos(r: &mut StdRng) -> SimplePosition {
        let width: usize = r.random_range(1..4);
        let height: usize = r.random_range(1..4);
        let mut pos = SimplePosition::new_game(width, height);
        let mut moves = pos.legal_moves();
        moves.as_mut_slice().shuffle(r);
        let max_remaining_moves = 9; // Limits running cost of naive minimax
        let min_move_count: usize =
            if moves.len() > max_remaining_moves { moves.len() - max_remaining_moves } else { 0 };
        let move_count = r.random_range(min_move_count..moves.len() + 1);
        for i in 0..move_count {
            let m = moves[i];
            pos.make_move(m);
        }
        pos
    }

    // Dumb evaluation algorithm to compare to optimised one
    fn naive_minimax(pos: &mut SimplePosition) -> isize {
        let moves = pos.legal_moves();
        if moves.is_empty() {
            return 0;
        }
        let mut result = isize::MIN;
        for &m in &moves {
            let outcome = pos.make_move(m);
            let captures = outcome.coins_captured as isize;
            let m_val = if captures > 0 { captures + naive_minimax(pos) } else { -naive_minimax(pos) };
            pos.undo_move(m);
            result = cmp::max(result, m_val);
        }
        result
    }

    #[test]
    fn matches_naive_minimax() {
        let test_time_s = 10 as f64;
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 123;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let mut i = 0;
        let start_time = Instant::now();
        loop {
            let mut pos = make_random_pos(&mut r);
            let expected_val = naive_minimax(&mut pos);
            let (val, best_move) = eval(&pos);
            assert_eq!(expected_val, val, "SimplePosition {} value matches naive minimax", i);

            if !pos.is_end_of_game() {
                let best_move = best_move.unwrap();
                let outcome = pos.make_move(best_move);
                let captures = outcome.coins_captured as isize;
                let (next_val, _) = eval(&pos);
                let expected_next_val = if captures > 0 { expected_val - captures } else { -expected_val };
                assert_eq!(expected_next_val, next_val);
            }

            let elapsed = start_time.elapsed();
            if elapsed.as_secs_f64() >= test_time_s {
                break;
            }
            i += 1;
        }
    }

    // Naive value of a single move, for comparison with eval_with_moves
    fn naive_move_value(pos: &mut SimplePosition, m: Move) -> isize {
        let captures = pos.make_move(m).coins_captured as isize;
        let next_val = naive_minimax(pos);
        pos.undo_move(m);
        if captures > 0 { captures + next_val } else { -next_val }
    }

    #[test]
    fn eval_with_moves_matches_naive_minimax() {
        let test_time_s = 5 as f64;
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 77;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let start_time = Instant::now();
        let mut i = 0;
        while start_time.elapsed().as_secs_f64() < test_time_s {
            let mut pos = make_random_pos(&mut r);
            let (val, per_move) = eval_with_moves(&pos);
            assert_eq!(naive_minimax(&mut pos), val, "Position {}: {}", i, pos);
            let legal_moves = pos.legal_moves();
            assert_eq!(legal_moves.len(), per_move.len());
            for m in legal_moves {
                assert_eq!(naive_move_value(&mut pos, m), per_move[&m], "Position {}, move {}: {}", i, m, pos);
            }
            if let Some(&best) = per_move.values().max() {
                assert_eq!(val, best);
            }
            i += 1;
        }
    }

    #[test]
    fn eval_with_moves_compound() {
        // By the double-chain formula (4 - 2n), two closed 3-chains are worth -2 to the
        // player to move, and since every move opens a chain, every move has that value.
        let pos = CompoundPosition::new(vec![make_chain(3), make_chain(3)]);
        let (val, per_move) = eval_with_moves(&pos);
        assert_eq!(-2, val);
        assert_eq!(pos.legal_moves().len(), per_move.len());
        assert!(per_move.values().all(|&v| v == -2), "{:?}", per_move);
    }

    #[test]
    fn eval_with_moves_end_of_game() {
        let (val, per_move) = eval_with_moves(&SimplePosition::new_end_game(2, 2));
        assert_eq!(0, val);
        assert!(per_move.is_empty());
    }

    #[test]
    fn canonical_moves_in_chains() {
        // Closed chain: no captures at all
        assert!(canonical_moves(&make_chain(3)).is_empty());

        // Opened 3-chain: taking the first coin leaves it loony, so is canonical
        let mut chain = make_chain(3);
        chain.make_move(Move::new(0, 0, Side::Left));
        assert_eq!(vec![Move::new(0, 0, Side::Right)], canonical_moves(&chain));

        // Opened 2-chain with another chain left: taking the first coin gives up the
        // double-dealing option, so isn't canonical
        let mut chains = double_chain(2);
        chains.make_move(Move::new(0, 0, Side::Left));
        assert!(canonical_moves(&chains).is_empty());

        // But if it's the last chain, there's nothing to gain by double-dealing, so it is
        let mut chain = make_chain(2);
        chain.make_move(Move::new(0, 0, Side::Left));
        assert_eq!(vec![Move::new(0, 0, Side::Right)], canonical_moves(&chain));

        // Likewise the last two coins of a longer last chain
        let mut chain = make_chain(4);
        for x in 0..3 {
            chain.make_move(Move::new(x, 0, Side::Left));
        }
        assert_eq!(vec![Move::new(2, 0, Side::Right)], canonical_moves(&chain));

        // A single capturable coin in a position which isn't loony is free to take
        let mut chain = make_chain(1);
        chain.make_move(Move::new(0, 0, Side::Left));
        assert_eq!(vec![Move::new(0, 0, Side::Right)], canonical_moves(&chain));
    }

    // Whether captures alone can take every remaining coin, found by making them: an
    // independent check of EvaluablePosition::can_capture_all
    fn can_capture_all_by_play<M, P>(pos: &mut P) -> bool
    where
        M: Copy,
        P: EvaluablePosition<M>,
    {
        // Making a move never makes another one illegal, so list the legal moves once, and
        // make and remove the captures among them, pass by pass, until a pass finds none.
        let mut remaining = pos.legal_moves();
        let mut made = Vec::new();
        loop {
            let made_before = made.len();
            remaining.retain(|&m| {
                if pos.would_capture(m) == 0 {
                    return true;
                }
                pos.make_move(m);
                made.push(m);
                false
            });
            if remaining.is_empty() || made.len() == made_before {
                break;
            }
        }
        let result = remaining.is_empty();
        for &m in made.iter().rev() {
            pos.undo_move(m);
        }
        result
    }

    #[test]
    fn can_capture_all_matches_play() {
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 7;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let (mut can, mut cannot) = (0, 0);
        for _ in 0..1000 {
            let mut pos = make_random_pos(&mut r);
            let expected = can_capture_all_by_play(&mut pos);
            assert_eq!(expected, pos.can_capture_all(), "{}", pos);
            if expected { can += 1 } else { cannot += 1 }
        }
        assert!(can > 0 && cannot > 0, "can {}, cannot {}", can, cannot);
    }

    #[test]
    fn canonical_moves_are_optimal() {
        // Every canonical move achieves the value of the position
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 42;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let mut checked = 0;
        for _ in 0..300 {
            let pos = make_random_pos(&mut r);
            let canonical = canonical_moves(&pos);
            if canonical.is_empty() {
                continue;
            }
            let (val, per_move) = eval_with_moves(&pos);
            for m in canonical {
                assert_eq!(val, per_move[&m], "Canonical move {} in {}", m, pos);
                checked += 1;
            }
        }
        assert!(checked > 0);
    }

    #[test]
    fn evaluator_reuse_matches_fresh_evaluation() {
        // One evaluator shared across many positions (including games played on from them)
        // must give exactly the same results as evaluating each from scratch
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 99;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let mut evaluator = Evaluator::new();
        for _ in 0..200 {
            let mut pos = CompoundPosition::from_single(make_random_pos(&mut r));
            while !pos.is_end_of_game() {
                let (val, per_move) = evaluator.eval_with_moves(&pos);
                assert_eq!(eval_with_moves(&pos), (val, per_move.clone()), "{}", pos);
                let best = per_move.iter().find(|&(_, &v)| v == val).map(|(&m, _)| m).unwrap();
                pos.make_move(best);
            }
        }
        assert!(evaluator.cached_positions() > 0);
        evaluator.clear();
        assert_eq!(0, evaluator.cached_positions());
    }

    #[test]
    fn limited_evaluation() {
        let pos = CompoundPosition::from_single(ex3p12());
        // Not enough budget: gives up, but whatever it cached is still correct
        let mut evaluator = Evaluator::new();
        assert_eq!(None, evaluator.eval_with_moves_limited(&pos, 10));
        assert!(evaluator.cached_positions() > 0);
        assert_eq!(eval_with_moves(&pos), evaluator.eval_with_moves(&pos));
        // With the position already evaluated, no new positions are needed
        assert_eq!(Some(eval_with_moves(&pos)), evaluator.eval_with_moves_limited(&pos, 0));
        // Positions whose values are already known to cost nothing extra: end of game
        let end = CompoundPosition::from_single(SimplePosition::new_end_game(2, 2));
        assert_eq!(Some((0, HashMap::new())), Evaluator::new().eval_with_moves_limited(&end, 0));
    }

    #[test]
    fn limited_evaluation_after_aborts_matches_fresh() {
        // Repeatedly giving up partway, on random positions, never leaves wrong values cached
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 7;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let mut evaluator = Evaluator::new();
        for i in 0..300 {
            let pos = CompoundPosition::from_single(make_random_pos(&mut r));
            let _ = evaluator.eval_with_moves_limited(&pos, i % 7);
            assert_eq!(eval_with_moves(&pos), evaluator.eval_with_moves(&pos), "{}", pos);
        }
    }

    #[test]
    fn evaluator_reuse_saves_work() {
        // After evaluating a position, evaluating the position after the best move
        // finds almost everything it needs already cached
        let mut pos = CompoundPosition::from_single(ex3p12());
        let mut evaluator = Evaluator::new();
        let (_, best) = evaluator.eval(&pos);
        let after_first = evaluator.cached_positions();
        pos.make_move(best.unwrap());
        evaluator.eval_with_moves(&pos);
        let added = evaluator.cached_positions() - after_first;
        let mut fresh = Evaluator::new();
        fresh.eval_with_moves(&pos);
        assert!(added * 2 < fresh.cached_positions(), "added {} vs fresh {}", added, fresh.cached_positions());
    }

    #[test]
    fn bounded_evaluator_matches_fresh_evaluation() {
        // An evaluator caching far fewer positions than it needs still gives the right
        // results, whether shared across many positions or evaluating one in small chunks
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 41;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let mut evaluator = Evaluator::with_max_cached(50);
        for _ in 0..100 {
            let pos = CompoundPosition::from_single(make_random_pos(&mut r));
            assert_eq!(eval_with_moves(&pos), evaluator.eval_with_moves(&pos), "{}", pos);
            assert!(evaluator.cached_positions() <= 50);
        }

        // With chunks so small and a cache this small, each chunk can forget the values found
        // by earlier ones as fast as it finds new ones, so the evaluation never finishes.
        // Growing the chunks in proportion to the work done so far ensures it finishes.
        let pos = CompoundPosition::from_single(ex3p12());
        let expected = eval_with_moves(&pos);
        let mut evaluator = Evaluator::with_max_cached(1000);
        let mut chunks = 0;
        let result = loop {
            chunks += 1;
            assert!(chunks < 1000, "Chunked evaluation not finishing");
            let chunk = cmp::max(100, evaluator.positions_evaluated() as usize / 16);
            if let Some(result) = evaluator.eval_with_moves_limited(&pos, chunk) {
                break result;
            }
        };
        assert_eq!(expected, result);
        assert!(chunks > 1);
        assert!(evaluator.positions_evaluated() > evaluator.cached_positions() as u64);
        // Each position evaluated is either still cached or has been forgotten
        assert_eq!(1000, evaluator.max_cached());
        assert_eq!(
            evaluator.positions_evaluated(),
            evaluator.cached_positions() as u64 + evaluator.positions_forgotten()
        );
    }

    #[test]
    fn captures_are_the_capturing_moves() {
        // captures lists each legal move which captures, once (in either of its forms)
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 17;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let mut double = 0;
        for _ in 0..1000 {
            let pos = make_random_pos(&mut r);
            let captures = pos.captures();
            let expected: Vec<Move> = pos.legal_moves().into_iter().filter(|&m| pos.would_capture(m) > 0).collect();
            assert_eq!(expected.len(), captures.len(), "{:?} vs {:?} in {}", captures, expected, pos);
            for &m in &expected {
                assert_eq!(1, captures.iter().filter(|&&c| pos.moves_equivalent(m, c)).count(), "{} in {}", m, pos);
                if pos.would_capture(m) == 2 {
                    double += 1;
                }
            }
        }
        assert!(double > 0);

        let mut cpos = CompoundPosition::new(vec![make_chain(2), make_chain(3)]);
        assert!(cpos.captures().is_empty());
        cpos.make_move(CPosMove::new(1, 0, 0, Side::Left));
        assert_eq!(vec![CPosMove::new(1, 0, 0, Side::Right)], cpos.captures());
    }

    #[test]
    fn window_results_are_bounds() {
        // A search with a window (alpha, beta) gives the exact value if it is strictly inside
        // the window, an upper bound if at or below alpha, and a lower bound if at or above
        // beta. Searching many positions with one cache also checks that cached bounds are
        // only used where they are enough.
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 13;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let mut cache = Cache::unbounded();
        let (mut exact, mut upper, mut lower) = (0, 0, 0);
        for _ in 0..1000 {
            let mut pos = make_random_pos(&mut r);
            let true_val = naive_minimax(&mut pos);
            let alpha = r.random_range(-6i32..6) as isize;
            let beta = alpha + r.random_range(1i32..4) as isize;
            let mut search = Search::new(&mut cache, usize::MAX);
            let (val, _) = eval_cache(&mut pos, alpha, beta, &mut search);
            if val <= alpha {
                assert!(
                    true_val <= val,
                    "{} not an upper bound on {} in ({}, {}): {}",
                    val,
                    true_val,
                    alpha,
                    beta,
                    pos
                );
                upper += 1;
            } else if val >= beta {
                assert!(true_val >= val, "{} not a lower bound on {} in ({}, {}): {}", val, true_val, alpha, beta, pos);
                lower += 1;
            } else {
                assert_eq!(true_val, val, "in ({}, {}): {}", alpha, beta, pos);
                exact += 1;
            }
        }
        assert!(exact > 0 && upper > 0 && lower > 0, "exact {}, upper {}, lower {}", exact, upper, lower);
    }

    #[test]
    fn moves_left_out_as_not_distinct_have_same_values() {
        // Each legal move which isn't a distinct move cuts a ground string of a coin whose
        // first ground string is a distinct move, and has the same value as that move, both
        // in Dots-and-Boxes and in Nimstring
        let mut seed: [u8; 32] = [0; 32];
        seed[0] = 31;
        let mut r: StdRng = SeedableRng::from_seed(seed);
        let mut checked = 0;
        for _ in 0..300 {
            let pos = make_random_pos(&mut r);
            let distinct = pos.distinct_moves();
            let (_, values) = eval_with_moves(&pos);
            let (_, nim_values) = nimstring::calc_value_with_moves(&pos);
            for m in pos.legal_moves() {
                if distinct.contains(&m) {
                    continue;
                }
                let kept = *distinct
                    .iter()
                    .find(|k| k.x == m.x && k.y == m.y && pos.offset(k.x, k.y, k.side).is_none())
                    .unwrap_or_else(|| panic!("No distinct ground string for {} in {}", m, pos));
                assert_eq!(values[&kept], values[&m], "{} vs {} in {}", kept, m, pos);
                assert_eq!(nim_values[&kept], nim_values[&m], "{} vs {} in {}", kept, m, pos);
                checked += 1;
            }
        }
        assert!(checked > 0);
    }

    // TODO: Test that rotations and reflections do not affect the evaluation

    //    #[test]
    //    fn eval_p50() {
    //        let mut pos = p50();
    //        let (val, best_move) = eval(&pos);
    //        let best_move = best_move.unwrap();
    //        assert_eq!(4, val);
    //        assert!(pos.moves_equivalent(best_move, Move{x: 0, y: 3, side: Side::Right})
    //                || pos.moves_equivalent(best_move, Move{x: 0, y: 3, side: Side::Bottom})
    //                || pos.moves_equivalent(best_move, Move{x: 0, y: 3, side: Side::Left}));
    //    }
}
