use crate::part1::Direction::*;
use crate::part1::*;

use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::{
    BTreeMap, BTreeSet, BinaryHeap, HashMap, VecDeque,
};

pub const MAX_K: usize = 12;

type StateId = usize;
type StepCount = usize;
type SearchQueue = BinaryHeap<(
    Reverse<StepCount>,
    Reverse<StepCount>,
    IndexedState,
)>;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub struct RegionState {
    pub positions: [Position; MAX_K],
    pub len: usize,
}

impl RegionState {
    pub fn from_iter_positions<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = Position>,
    {
        let mut positions =
            [Position { x: 0, y: 0 }; MAX_K];
        let mut len = 0;

        for pos in iter {
            assert!(len < MAX_K);
            positions[len] = pos;
            len += 1;
        }

        Self { positions, len }
    }

    pub fn as_slice(&self) -> &[Position] {
        &self.positions[..self.len]
    }
}

impl Labyrinth {
    fn can_step_one(
        &self,
        pos: Position,
        direction: Direction,
    ) -> Option<Position> {
        let Position { x, y } = pos;

        let target = match direction {
            Left if x > 0 => Position { x: x - 1, y },
            Right if x + 1 < self.width => {
                Position { x: x + 1, y }
            }
            Up if y > 0 => Position { x, y: y - 1 },
            Down if y + 1 < self.height => {
                Position { x, y: y + 1 }
            }
            _ => return None,
        };

        (!self.is_crystal_at(target)).then_some(target)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Automaton<T: Ord + Clone> {
    pub start: T,
    pub accepting: T,
    pub transitions: BTreeMap<(T, Direction), T>,
}

impl Automaton<Position> {
    pub fn into_indexed(self) -> IndexedAutomaton {
        IndexedAutomaton::from(&self)
    }
}

impl From<Labyrinth> for Automaton<Position> {
    fn from(lab: Labyrinth) -> Self {
        Automaton::from(&lab)
    }
}

impl From<&Labyrinth> for Automaton<Position> {
    fn from(lab: &Labyrinth) -> Self {
        let start = lab.robot;
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        let mut accepting = None;
        let mut transitions: BTreeMap<
            (Position, Direction),
            Position,
        > = BTreeMap::new();

        visited.insert(start);
        queue.push_back(start);

        while let Some(pos) = queue.pop_front() {
            if lab.tile_at(pos) == Some(TileType::Shelter) {
                accepting = Some(pos);
            }

            for dir in DIRECTIONS {
                let next_position = lab
                    .can_step_one(pos, dir)
                    .unwrap_or(pos);
                transitions
                    .insert((pos, dir), next_position);

                if visited.insert(next_position) {
                    queue.push_back(next_position);
                }
            }
        }

        Self {
            start,
            accepting: accepting.unwrap_or(start),
            transitions,
        }
    }
}

fn get_or_insert_pos(
    pos_to_id: &mut HashMap<Position, StateId>,
    id_to_pos: &mut Vec<Position>,
    pos: Position,
) -> StateId {
    if let Some(&id) = pos_to_id.get(&pos) {
        id
    } else {
        let id = id_to_pos.len();
        pos_to_id.insert(pos, id);
        id_to_pos.push(pos);
        id
    }
}

fn compute_dist_to_goal(
    state_count: usize,
    accept_id: StateId,
    predecessors: &[Vec<StateId>],
) -> Vec<StepCount> {
    let mut dist_to_goal: Vec<StepCount> =
        vec![usize::MAX; state_count];
    let mut queue: VecDeque<StateId> = VecDeque::new();
    dist_to_goal[accept_id] = 0;
    queue.push_back(accept_id);

    while let Some(current_state_id) = queue.pop_front() {
        let candidate_dist: StepCount =
            dist_to_goal[current_state_id] + 1;
        for &pred_state_id in
            &predecessors[current_state_id]
        {
            if candidate_dist < dist_to_goal[pred_state_id]
            {
                dist_to_goal[pred_state_id] =
                    candidate_dist;
                queue.push_back(pred_state_id);
            }
        }
    }

    dist_to_goal
}

/// After an automaton is built, we don't really need the exact positions anymore.
/// We only care about the graph structure of the automaton.
/// `IndexedAutomaton` represents the automaton using `StateId`s for the states instead of `Position`.
/// This allows for faster lookups and a smaller memory footprint.
pub struct IndexedAutomaton {
    start_id: StateId,
    accept_id: StateId,
    next_states: Vec<[StateId; 4]>,
    dist_to_goal: Vec<StepCount>,
}

impl From<&Automaton<Position>> for IndexedAutomaton {
    fn from(automaton: &Automaton<Position>) -> Self {
        let mut position_to_state_id: HashMap<
            Position,
            StateId,
        > = HashMap::new();
        let mut state_id_to_position: Vec<Position> =
            Vec::new();

        let start_id = get_or_insert_pos(
            &mut position_to_state_id,
            &mut state_id_to_position,
            automaton.start,
        );
        let accept_id = get_or_insert_pos(
            &mut position_to_state_id,
            &mut state_id_to_position,
            automaton.accepting,
        );
        for position in automaton.states() {
            get_or_insert_pos(
                &mut position_to_state_id,
                &mut state_id_to_position,
                position,
            );
        }

        let state_count: usize = state_id_to_position.len();
        let mut next_states: Vec<[StateId; 4]> =
            vec![[0; 4]; state_count];
        let mut predecessors: Vec<Vec<StateId>> =
            vec![Vec::new(); state_count];

        for direction in DIRECTIONS {
            for from_state_id in 0..state_count {
                let from_pos: Position =
                    state_id_to_position[from_state_id];
                let to_pos: Position = automaton
                    .transitions
                    .get(&(from_pos, direction))
                    .copied()
                    .unwrap_or(from_pos);
                let to_state_id: StateId =
                    get_or_insert_pos(
                        &mut position_to_state_id,
                        &mut state_id_to_position,
                        to_pos,
                    );
                next_states[from_state_id][direction.index()] =
                    to_state_id;
                predecessors[to_state_id]
                    .push(from_state_id);
            }
        }

        let dist_to_goal: Vec<StepCount> =
            compute_dist_to_goal(
                state_count,
                accept_id,
                &predecessors,
            );

        Self {
            start_id,
            accept_id,
            next_states,
            dist_to_goal,
        }
    }
}

/// Joint state across multiple `IndexedAutomaton`s in a `Region`,
/// stored as `usize`s (= `StateId`s) in a fixed-size array on the stack for fast access.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
struct IndexedState {
    ids: [StateId; MAX_K],
    len: usize,
}

impl IndexedState {
    fn from_ids<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = StateId>,
    {
        let mut ids: [StateId; MAX_K] = [0; MAX_K];
        let mut len: usize = 0;

        for id in iter {
            assert!(len < MAX_K);
            ids[len] = id;
            len += 1;
        }

        Self { ids, len }
    }

    #[inline(always)]
    fn step(
        &self,
        labs: &[IndexedAutomaton],
        direction: Direction,
    ) -> Self {
        let mut next_state: IndexedState = *self;
        for i in 0..self.len {
            next_state.ids[i] = labs[i].next_states[self.ids[i]]
                [direction.index()];
        }
        next_state
    }
}

fn lower_bound(
    labs: &[IndexedAutomaton],
    state: &IndexedState,
) -> StepCount {
    (0..state.len)
        .map(|i| labs[i].dist_to_goal[state.ids[i]])
        .max()
        .unwrap_or(0)
}

impl Direction {
    #[inline(always)]
    pub const fn index(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
            Self::Up => 2,
            Self::Down => 3,
        }
    }
}

impl<T> Region<T> {
    pub fn map<U, F>(self, f: F) -> Region<U>
    where
        F: FnMut(T) -> U,
    {
        Region(self.0.into_iter().map(f).collect())
    }

    pub fn par_map<U, F>(&self, f: F) -> Region<U>
    where
        T: Sync,
        U: Send,
        F: Fn(&T) -> U + Sync + Send,
    {
        Region(self.0.par_iter().map(f).collect())
    }
}

impl Region<IndexedAutomaton> {
    fn start_state(&self) -> IndexedState {
        IndexedState::from_ids(
            self.0.iter().map(|lab| lab.start_id),
        )
    }

    fn accept_state(&self) -> IndexedState {
        IndexedState::from_ids(
            self.0.iter().map(|lab| lab.accept_id),
        )
    }

    pub fn shortest_path_len(&self) -> Option<StepCount> {
        let start = self.start_state();
        let goal = self.accept_state();

        if start == goal {
            return Some(0);
        }

        let mut min_steps_to: HashMap<
            IndexedState,
            StepCount,
        > = HashMap::from([(start, 0)]);

        // `BinaryHeap` is a max-heap, so `Reverse` makes it pop the lowest
        // `steps + lower_bound` first, breaking ties by fewest `steps` taken so far.
        let mut queue: SearchQueue = BinaryHeap::from([(
            Reverse(lower_bound(&self.0, &start)),
            Reverse(0),
            start,
        )]);

        while let Some((
            _,
            Reverse(stepcount_to_state),
            state,
        )) = queue.pop()
        {
            if min_steps_to.get(&state).is_none_or(
                |&best_known_stepcount| {
                    stepcount_to_state
                        > best_known_stepcount
                },
            ) {
                continue;
            }
            if state == goal {
                return Some(stepcount_to_state);
            }

            expand_neighbors(
                &self.0,
                state,
                stepcount_to_state,
                &mut min_steps_to,
                &mut queue,
            );
        }

        None
    }
}

fn expand_neighbors(
    labs: &[IndexedAutomaton],
    state: IndexedState,
    stepcount_to_state: StepCount,
    min_steps_to: &mut HashMap<IndexedState, StepCount>,
    queue: &mut SearchQueue,
) {
    let stepcount_to_next_state: StepCount =
        stepcount_to_state + 1;

    for direction in DIRECTIONS {
        let next_state: IndexedState =
            state.step(labs, direction);
        if min_steps_to.get(&next_state).is_some_and(
            |&best_known_stepcount| {
                best_known_stepcount
                    <= stepcount_to_next_state
            },
        ) {
            continue;
        }
        min_steps_to.insert(next_state, stepcount_to_next_state);
        queue.push((
            Reverse(
                stepcount_to_next_state
                    + lower_bound(labs, &next_state),
            ),
            Reverse(stepcount_to_next_state),
            next_state,
        ));
    }
}

impl From<Region<Labyrinth>> for Automaton<RegionState> {
    fn from(region: Region<Labyrinth>) -> Self {
        Automaton::from(&region)
    }
}

impl From<&Region<Labyrinth>> for Automaton<RegionState> {
    fn from(region: &Region<Labyrinth>) -> Self {
        assert!(region.0.len() <= MAX_K);

        let parts: Vec<Automaton<Position>> = region
            .0
            .par_iter()
            .map(Automaton::from)
            .collect();

        let start = RegionState::from_iter_positions(
            parts.iter().map(|a| a.start),
        );
        let accepting = RegionState::from_iter_positions(
            parts.iter().map(|a| a.accepting),
        );

        let mut visited: BTreeSet<RegionState> =
            BTreeSet::new();
        let mut queue: VecDeque<RegionState> =
            VecDeque::new();
        let mut transitions: BTreeMap<
            (RegionState, Direction),
            RegionState,
        > = BTreeMap::new();

        visited.insert(start);
        queue.push_back(start);

        while let Some(state) = queue.pop_front() {
            for dir in DIRECTIONS {
                let mut next_positions: [Position; MAX_K] =
                    state.positions;
                for (i, automaton) in
                    parts.iter().enumerate()
                {
                    let position = state.positions[i];
                    next_positions[i] = automaton
                        .transitions
                        .get(&(position, dir))
                        .copied()
                        .unwrap_or(position);
                }
                let next_state = RegionState {
                    positions: next_positions,
                    len: state.len,
                };

                transitions
                    .insert((state, dir), next_state);

                if visited.insert(next_state) {
                    queue.push_back(next_state);
                }
            }
        }

        Self {
            start,
            accepting,
            transitions,
        }
    }
}

impl<T: Ord + Clone> Automaton<T> {
    pub fn states(&self) -> BTreeSet<T> {
        let mut states = BTreeSet::new();
        states.insert(self.start.clone());
        states.insert(self.accepting.clone());
        for ((from, _), to) in &self.transitions {
            states.insert(from.clone());
            states.insert(to.clone());
        }
        states
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let regions: Vec<Region<Labyrinth>> =
        parse_input(input);

    let product: usize = regions
        .into_par_iter()
        .map(|region: Region<Labyrinth>| {
            let automata = region.map(Automaton::from);
            let optimized_automata = automata.map(Automaton::into_indexed);
            optimized_automata.shortest_path_len().unwrap()
        })
        .product();

    Ok(product.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(
        "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################",
        "21"
    )]
    #[case(
        "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################",
        "16"
    )]
    #[case(
        "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
        "34"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}

mod graphviz {
    use super::*;

    impl<T: Ord + Clone> Automaton<T> {
        fn write_edges(
            &self,
            out: &mut String,
            node_id: impl Fn(&T) -> String,
        ) {
            let mut grouped: BTreeMap<(T, T), Vec<char>> =
                BTreeMap::new();
            for ((from, dir), to) in &self.transitions {
                let code = match dir {
                    Up => 'U',
                    Down => 'D',
                    Left => 'L',
                    Right => 'R',
                };
                grouped
                    .entry((from.clone(), to.clone()))
                    .or_default()
                    .push(code);
            }

            for ((from, to), mut codes) in grouped {
                codes.sort_unstable();
                let edge_label: String = codes
                    .into_iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                out.push_str(&format!(
                    "    {} -> {} [label=\"{edge_label}\"];\n",
                    node_id(&from),
                    node_id(&to),
                ));
            }
        }
    }

    impl Automaton<Position> {
        pub fn to_graphviz(&self) -> String {
            let mut out = String::from(
                "digraph Automaton {\n\
                 \x20   layout=neato;\n\
                 \x20   overlap=true;\n\
                 \x20   splines=curved;\n\n\
                 \x20   node [shape=circle, fixedsize=true, width=0.9];\n\
                 \x20   edge [fontsize=10];\n\n",
            );

            let spacing = 1.5_f64;
            let node_id = |pos: &Position| {
                format!("p_{}_{}", pos.x, pos.y)
            };

            for pos in self.states() {
                let id = node_id(&pos);
                let is_start = pos == self.start;
                let is_accept = pos == self.accepting;

                let mut label =
                    format!("({},{})", pos.x, pos.y);
                if is_start {
                    label.push_str("\\n[start]");
                }
                if is_accept {
                    label.push_str("\\n[S]");
                }

                let gx = pos.x as f64 * spacing;
                let gy = -(pos.y as f64 * spacing);

                let mut attrs = vec![
                    format!("label=\"{label}\""),
                    format!("pos=\"{gx},{gy}!\""),
                ];
                if is_accept {
                    attrs.push(
                        "shape=doublecircle".to_string(),
                    );
                }

                out.push_str(&format!(
                    "    {id} [{}];\n",
                    attrs.join(", ")
                ));
            }

            out.push('\n');
            self.write_edges(&mut out, node_id);
            out.push_str("}\n");
            out
        }
    }

    impl Automaton<RegionState> {
        pub fn to_graphviz(&self) -> String {
            let mut out = String::from(
                "digraph ProductAutomaton {\n\
                 \x20   layout=dot;\n\
                 \x20   overlap=false;\n\
                 \x20   splines=curved;\n\n\
                 \x20   node [shape=box];\n\
                 \x20   edge [fontsize=10];\n\n",
            );

            let node_id = |state: &RegionState| -> String {
                let parts: Vec<String> = state
                    .as_slice()
                    .iter()
                    .map(|p| format!("p_{}_{}", p.x, p.y))
                    .collect();
                format!("s_{}", parts.join("_"))
            };

            for (idx, state) in
                self.states().into_iter().enumerate()
            {
                let id = node_id(&state);
                let is_start = state == self.start;
                let is_accept = state == self.accepting;

                let tuple_str: String = state
                    .as_slice()
                    .iter()
                    .map(|p| format!("({},{})", p.x, p.y))
                    .collect::<Vec<_>>()
                    .join(",");
                let mut label =
                    format!("#{idx}: [{tuple_str}]");
                if is_start {
                    label.push_str("\\n[start]");
                }
                if is_accept {
                    label.push_str("\\n[S]");
                }

                let mut attrs =
                    vec![format!("label=\"{label}\"")];
                if is_accept {
                    attrs.push("peripheries=2".to_string());
                }

                out.push_str(&format!(
                    "    {id} [{}];\n",
                    attrs.join(", ")
                ));
            }

            out.push('\n');
            self.write_edges(&mut out, node_id);
            out.push_str("}\n");
            out
        }
    }
}
