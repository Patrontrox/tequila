// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes to a translated program that need its finished form, by the program's hash (`by_hash::Lowering`).
//!
//! After LarpSandwich Native by MochaMishu (GPL-3.0-or-later), `tools/pack/src/changes/water.rs` and `windows.rs`, which make them in the text of
//! a finished program. Here they are made in the translator's own module, for both versions. A rule that does not find exactly what it knows says
//! so and changes nothing (`Module::checked_rewrite` takes back what does not check out).
use super::opt::Tree;
use super::*;

type Why = &'static str;

/// How many pixels a group of the water programs is wide and high.
const GROUP: u32 = 8;

/// Where in the pixel a window is asked, as parts of it.
const PLACES: [[f32; 2]; 4] = [[-0.125, -0.375], [0.375, -0.125], [0.125, 0.375], [-0.375, 0.125]];

/// Where the next line goes: before line `at` of a block's body.
#[derive(Clone, Copy)]
struct Here {
    block: usize,
    at: usize,
}

/// The parts of a window's curve in a program.
struct Curve {
    pane: V,
    /// What a curtain lets through at the most, and whether there is one.
    most: V,
    kind: V,
    /// Whether the room is seen at all.
    seen: V,
    light: V,
    open: V,
    own: V,
}

impl Module {
    pub(crate) fn water_rule(&mut self) -> Result<(), Why> {
        self.checked(|m| m.fill_water_cells().map(|_| ()))
    }

    pub(crate) fn window_rule(&mut self) -> Result<(), Why> {
        self.checked(Self::steady_windows)
    }

    pub(crate) fn holes_rule(&mut self) -> Result<(), Why> {
        self.checked(Self::every_ray_looks)
    }

    /// A rule, taken back if the program does not check out behind it. Some forms of the largest programs do not check out before it either (a phi names
    /// a block that is gone; the writer leaves it out): there it is made without that. Its lines stand right behind what they read.
    fn checked(&mut self, rule: impl FnOnce(&mut Self) -> Result<(), Why>) -> Result<(), Why> {
        if self.ssa_check().is_err() {
            return rule(self);
        }
        let mut why = "it does not check out";
        self.checked_rewrite(|m| rule(m).map_err(|e| why = e).is_ok()).then_some(()).ok_or(why)
    }

    /// Bit 7 of the number of holes a ray may go through says that every ray looks for them, from whatever surface it comes.
    ///
    /// Where a ray meets a card with holes in it (leaves, a fence) it has to look into the card's picture. The game has only marked surfaces do so, the
    /// nearly perfect mirrors: for all others such a card is solid. The engine never sets that bit (`larp-rays` does); without it all is as it was.
    fn every_ray_looks(&mut self) -> Result<(), Why> {
        let is = |m: &Self, v: V, number: i64| m.int_value(v) == Some(number);
        // What is compared with a number, whichever stands first.
        let equals = |m: &Self, v: V, number: i64| match m.made_by(v) {
            Some(&Op::Cmp(pred::EQ, a, b)) if is(m, a, number) => Some(b),
            Some(&Op::Cmp(pred::EQ, a, b)) if is(m, b, number) => Some(a),
            _ => None,
        };
        let either = |m: &Self, v: V| match m.made_by(v) {
            Some(&Op::Bin(Bin::Or, a, b)) => Some([a, b]),
            _ => None,
        };
        // Whether a surface is not marked: then as many holes as are said, and for a marked one no more than one.
        let is_unmarked = |m: &Self, v: V| equals(m, v, 0).and_then(|flag| m.both(flag)).is_some_and(|two| two.iter().any(|x| is(m, *x, 1 << 27)));
        let (few, said, unmarked) = self
            .only(|m, v| {
                let &Op::Select(stays, few, one) = m.made_by(v)? else { return None };
                let [said, low] = m.both(few)?;
                let one_of = either(m, stays)?.into_iter().find_map(|v| either(m, v))?;
                let unmarked = one_of.into_iter().find(|v| is_unmarked(m, *v))?;
                (is(m, one, 1) && is(m, low, 255) && matches!(m.made_by(said), Some(Op::Select(..)))).then_some((few, said, unmarked))
            })?
            .ok_or("no number of holes")?;
        // And whether a ray looks at all: where the same bit is set.
        let gate = self
            .only(|m, v| match m.dx_call(equals(m, v, 1)?)? {
                (52, args) if is(m, args[1], 1) && is(m, args[2], 27) => Some(v),
                _ => None,
            })?
            .ok_or("nothing asks whether a surface is marked")?;
        let reader = |m: &Self, of: V| {
            let reads = |i: &u32| {
                let mut reads = false;
                for_each_operand(&m.insts[*i as usize].op, |v| reads |= v == of);
                reads
            };
            let all: Vec<u32> = m.blocks.iter().flat_map(|b| b.phis.iter().chain(&b.body)).copied().filter(reads).collect();
            let branch = m.blocks.iter().any(|b| matches!(b.term, Some(Term::CondBr(c, ..)) if c == of));
            match all[..] {
                [one] if !branch => Ok(one),
                _ => Err("it is asked in more places than one"),
            }
        };
        let (holds, looks) = (reader(self, unmarked)?, reader(self, gate)?);
        let mut here = self.before(holds)?;
        let (i32t, i1) = (self.int(32), self.int(1));
        let [bit, none, low] = [128, 0, 127].map(|n| self.i32(n));
        let bit = self.put(&mut here, i32t, Op::Bin(Bin::And, said, bit));
        let every = self.put(&mut here, i1, Op::Cmp(pred::NE, bit, none));
        for (reader, old) in [(holds, unmarked), (looks, gate)] {
            let mut here = self.before(reader)?;
            let new = self.put(&mut here, i1, Op::Bin(Bin::Or, old, every));
            map_operands(&mut self.insts[reader as usize].op, |v| if *v == old { *v = new });
        }
        if let V::Inst(few) = few {
            self.insts[few as usize].op = Op::Bin(Bin::And, said, low);
        }
        Ok(())
    }

    /// What a group of 8x8 pixels of water writes into the volumes of light and haze goes into every cell whose middle lies in the group.
    ///
    /// It went into the one cell a chosen pixel lies in, but a group is wider than a cell: of 214x120 cells 160x90 were written, and the others kept
    /// the thin mist of the frame before. Glass under water goes by that volume alone.
    pub(crate) fn fill_water_cells(&mut self) -> Result<usize, Why> {
        let slice_of = |m: &Self, i: u32| match m.dx_call(V::Inst(i)) {
            Some((67, args)) => match args[4] {
                V::Const(c) if matches!(m.consts[c as usize].1, Const::Undef) => None,
                _ => Some([args[2], args[3]]),
            },
            _ => None,
        };
        let writes: Vec<(u32, [V; 2])> =
            self.blocks.iter().flat_map(|b| &b.body).filter_map(|&i| slice_of(self, i).map(|at| (i, at))).collect();
        if writes.is_empty() {
            return Err("it writes into no volume");
        }
        let mut known: Vec<(V, [V; 2])> = Vec::new();
        for (_, at) in &writes {
            for &one in at {
                if known.iter().all(|k| k.0 != one) {
                    let cells = self.cells_of(one)?;
                    known.push((one, cells));
                }
            }
        }
        for (write, at) in &writes {
            let [x, y] = at.map(|one| known.iter().find(|k| k.0 == one).map(|k| k.1).unwrap());
            let mut here = self.before(*write)?;
            for (across, down) in [(1, 0), (0, 1), (1, 1)] {
                let mut again = self.insts[*write as usize].clone();
                if let Op::Call(_, args) = &mut again.op {
                    (args[2], args[3]) = (x[across], y[down]);
                }
                self.put(&mut here, again.ty, again.op);
            }
            if let Op::Call(_, args) = &mut self.insts[*write as usize].op {
                (args[2], args[3]) = (x[0], y[0]);
            }
        }
        Ok(writes.len())
    }

    /// The first and the last cell, across or down, whose middle lies in the group of the pixel whose cell is `one` (that cell, where a group has no
    /// cell's middle). Worked out alike for the end of one group and the beginning of the next: no cell is left out, and none has two.
    fn cells_of(&mut self, one: V) -> Result<[V; 2], Why> {
        let cell = self.one_way(one, |m, v| matches!(m.made_by(v), Some(Op::Cast(Cast::FpToUi, _)))).ok_or("a write into a cell that is not a pixel's")?;
        let Some(&Op::Cast(_, across)) = self.made_by(cell) else { return Err("a cell") };
        // (For some cards nought times anything is made nought by a select around the product.)
        let across = self.one_way(across, |m, v| m.product(v).is_some()).ok_or("a cell that is no product")?;
        let [a, b] = self.product(across).ok_or("a cell that is no product")?;
        let middle = |m: &Self, v: V| {
            let place = m.one_way(v, |m, v| m.product(v).is_some_and(|[a, b]| m.middle(a).or(m.middle(b)).is_some()))?;
            let [a, b] = m.product(place)?;
            m.middle(b).map(|pixel| (a, pixel)).or_else(|| m.middle(a).map(|pixel| (b, pixel)))
        };
        let (cells, (part, pixel)) =
            middle(self, b).map(|p| (a, p)).or_else(|| middle(self, a).map(|p| (b, p))).ok_or("a cell that is not of a pixel's middle")?;

        let mut here = self.behind(cell)?;
        let (i32t, f32t) = (self.int(32), self.float());
        let [mask, group, half, less] = [self.i32(!(GROUP - 1)), self.i32(GROUP), self.f32((-0.5f32).to_bits()), self.f32((-1f32).to_bits())];
        let first = self.put(&mut here, i32t, Op::Bin(Bin::And, pixel, mask));
        let behind = self.put(&mut here, i32t, Op::Bin(Bin::Add, first, group));
        let [from, to] = [first, behind].map(|pixel| {
            let p = self.put(&mut here, f32t, Op::Cast(Cast::UiToFp, pixel));
            let p = self.put(&mut here, f32t, Op::Bin(Bin::ExactMul, part, p));
            let p = self.put(&mut here, f32t, Op::Bin(Bin::ExactMul, cells, p));
            let p = self.put(&mut here, f32t, Op::Bin(Bin::ExactAdd, p, half));
            self.dx(&mut here, "unary.f32", 28, &[p])
        });
        let last = self.put(&mut here, f32t, Op::Bin(Bin::ExactAdd, to, less));
        let i1 = self.int(1);
        let any = self.put(&mut here, i1, Op::Cmp(pred::OGE, last, from));
        Ok([from, last].map(|edge| {
            let whole = self.put(&mut here, i32t, Op::Cast(Cast::FpToUi, edge));
            self.put(&mut here, i32t, Op::Select(any, whole, cell))
        }))
    }

    /// The curve that says how much of a lit window a slat or a curtain hides is asked at four places of the pixel.
    ///
    /// It was asked once, of a picture finer than the drawn one: slats a pixel or two apart became a pattern of all or nothing that stands and crawls
    /// in far towers. The values in front of the curve cannot be meaned instead: rooms get darker by it.
    pub(crate) fn steady_windows(&mut self) -> Result<(), Why> {
        let of = self.window_curve()?;
        let (block, _) = self.place_of(of.own).ok_or("a curve without a place")?;
        if [of.light, of.open].iter().any(|v| self.place_of(*v).is_none_or(|p| p.0 != block)) {
            return Err("what comes of the pane is not together");
        }
        let held = match self.dx_call(of.pane) {
            Some((7, args)) => Some(args[1]),
            _ => None,
        };
        let raw = held.unwrap_or(of.pane);
        let read = self.pane_read(raw)?;

        let old = [of.light, of.open, of.own];
        let readers: Vec<u32> = self.blocks.iter().flat_map(|b| b.phis.iter().chain(&b.body)).copied().collect();
        let ends: Vec<(usize, V)> =
            self.blocks.iter().enumerate().filter_map(|(n, b)| match b.term { Some(Term::CondBr(c, ..)) => Some((n, c)), _ => None }).collect();
        if ends.iter().any(|(_, c)| old.contains(c)) {
            return Err("a branch by what comes of the pane");
        }

        let places = self.four_places(read)?;
        let tree = self.dominator_tree();
        let after = [of.open, of.own].into_iter().filter_map(|v| self.place_of(v)).map(|p| p.1).max().unwrap_or(0);
        let mut here = Here { block, at: after };
        let (f32t, i1) = (self.float(), self.int(1));
        let [most, kind, seen] = [of.most, of.kind, of.seen].map(|v| self.bring(&mut here, v, &tree, 0));
        let (most, kind, seen) = (most?, kind?, seen?);
        // Where a pane is frosted its value comes from a blurred level: there it stays the one it is.
        let clear = self.put(&mut here, i1, Op::Cmp(pred::OEQ, raw, read));
        let mut sums: Option<[V; 3]> = None;
        for place in places {
            let place = if held.is_some() { self.dx(&mut here, "unary.f32", 7, &[place]) } else { place };
            let pane = self.put(&mut here, f32t, Op::Select(clear, place, of.pane));
            let these = self.curve_of(&mut here, pane, kind, most, seen);
            sums = Some(match sums {
                None => these,
                Some(so_far) => [0, 1, 2].map(|n| self.put(&mut here, f32t, Op::Bin(Bin::Add, so_far[n], these[n]))),
            });
        }
        let [room, with_own, opened] = sums.ok_or("no places")?;
        // The program multiplies the three again: they are taken apart so that the room's light and the pane's own come out as their means.
        let zero = self.f32(0);
        let mut part = |of: V, by: V, or: V| {
            let some = self.put(&mut here, i1, Op::Cmp(pred::OGT, by, zero));
            let share = self.put(&mut here, f32t, Op::Bin(Bin::SDiv, of, by));
            self.put(&mut here, f32t, Op::Select(some, share, or))
        };
        let light = part(room, opened, of.light);
        let own = part(with_own, room, of.own);
        let quarter = self.f32((1.0 / PLACES.len() as f32).to_bits());
        let open = self.put(&mut here, f32t, Op::Bin(Bin::Mul, opened, quarter));
        let new = [light, open, own];
        for i in readers {
            map_operands(&mut self.insts[i as usize].op, |v| {
                if let Some(n) = old.iter().position(|o| o == v) {
                    *v = new[n];
                }
            });
        }
        Ok(())
    }

    /// The game's curve for one value of the pane: the room's light with a curtain before it and all that hides it, that part of it in whose place the
    /// pane's own light is seen, and how open it is.
    fn curve_of(&mut self, here: &mut Here, pane: V, kind: V, most: V, seen: V) -> [V; 3] {
        let (f32t, i1) = (self.float(), self.int(1));
        let k = |m: &mut Self, x: f32| m.f32(x.to_bits());
        let [zero, one] = [k(self, 0.0), k(self, 1.0)];
        let steep = k(self, 6.375);
        let x = self.put(here, f32t, Op::Bin(Bin::Mul, pane, steep));
        let x = self.dx(here, "unary.f32", 7, &[x]);
        let by = k(self, -0.9);
        let thin = self.dx(here, "tertiary.f32", 46, &[x, by, one]);
        let less = k(self, -0.15686275);
        let x = self.put(here, f32t, Op::Bin(Bin::Add, pane, less));
        let steep = k(self, 1.1860465);
        let x = self.put(here, f32t, Op::Bin(Bin::Mul, x, steep));
        let x = self.dx(here, "unary.f32", 7, &[x]);
        let [by, add] = [k(self, -0.1), k(self, 0.1)];
        let thick = self.dx(here, "tertiary.f32", 46, &[x, by, add]);
        let limit = k(self, 0.15686275);
        let is_thin = self.put(here, i1, Op::Cmp(pred::OLT, pane, limit));
        let through = self.put(here, f32t, Op::Select(is_thin, thin, thick));
        let limit = k(self, 0.05);
        let covers = self.put(here, i1, Op::Cmp(pred::OGT, pane, limit));
        let covers = self.put(here, i1, Op::Bin(Bin::And, covers, kind));
        let covered = self.put(here, f32t, Op::Bin(Bin::Mul, most, through));
        let curtain = self.put(here, f32t, Op::Select(covers, covered, one));
        let x = self.put(here, f32t, Op::Bin(Bin::Sub, one, pane));
        let x = self.dx(here, "unary.f32", 7, &[x]);
        let open = self.put(here, f32t, Op::Select(seen, x, zero));
        let less = k(self, -0.19607);
        let x = self.put(here, f32t, Op::Bin(Bin::Add, pane, less));
        let steep = k(self, 1.2438895);
        let x = self.put(here, f32t, Op::Bin(Bin::Mul, x, steep));
        let solid = self.dx(here, "unary.f32", 7, &[x]);
        let [low, high, more] = [k(self, 0.09803922), k(self, 0.1764706), k(self, 0.4)];
        let above = self.put(here, i1, Op::Cmp(pred::OGT, pane, low));
        let below = self.put(here, i1, Op::Cmp(pred::OLT, pane, high));
        let between = self.put(here, i1, Op::Bin(Bin::And, above, below));
        let lit = self.put(here, f32t, Op::Bin(Bin::Add, solid, more));
        let own = self.put(here, f32t, Op::Select(between, lit, solid));
        let room = self.put(here, f32t, Op::Bin(Bin::Mul, curtain, open));
        let with_own = self.put(here, f32t, Op::Bin(Bin::Mul, room, own));
        [room, with_own, open]
    }

    /// How much of the pane there is: 0 is open, up to 0.157 a curtain one sees through, then what is solid.
    fn window_pane(&self) -> Result<V, Why> {
        self.only(|m, v| m.less(v).filter(|[_, more]| m.f32_value(*more) == Some(0.15686275)).map(|[less, _]| less))?.ok_or("no curve of a pane")
    }

    fn window_curve(&self) -> Result<Curve, Why> {
        let pane = self.window_pane()?;
        let over = |m: &Self, v: V, limit: f32| m.less(v).is_some_and(|[less, more]| more == pane && m.f32_value(less) == Some(limit));
        let under = |m: &Self, v: V, limit: f32| m.less(v).is_some_and(|[less, more]| less == pane && m.f32_value(more) == Some(limit));
        // The light of a room is multiplied by what a curtain lets through where there is one.
        let (covered, most) = self
            .only(|m, v| {
                let [a, b] = m.product(v)?;
                let through = |v: V| match m.made_by(v) {
                    Some(Op::Select(c, ..)) => m.both(*c).is_some_and(|two| two.iter().any(|v| over(m, *v, 0.15686275))),
                    _ => false,
                };
                if through(b) { Some((v, a)) } else { through(a).then_some((v, b)) }
            })?
            .ok_or("no curtain")?;
        let kind = self
            .only(|m, v| {
                let [a, b] = m.both(v)?;
                if over(m, a, 0.05) { Some(b) } else { over(m, b, 0.05).then_some(a) }
            })?
            .ok_or("nothing says whether there is a curtain")?;
        let light = self
            .only(|m, v| match m.made_by(v)? {
                Op::Phi(ways) if ways.len() == 2 && ways.iter().any(|w| m.one_way(w.0, |_, v| v == covered).is_some()) => ways.iter().any(|w| m.f32_value(w.0) == Some(1.0)).then_some(v),
                _ => None,
            })?
            .ok_or("a curtain's light goes another way")?;
        let (open, seen) = self
            .only(|m, v| match m.made_by(v)? {
                &Op::Select(seen, x, none) if m.f32_value(none) == Some(0.0) => {
                    let (7, args) = m.dx_call(x)? else { return None };
                    let Op::Bin(Bin::Sub, one, less) = m.made_by(args[1])? else { return None };
                    (*less == pane && m.f32_value(*one) == Some(1.0)).then_some((v, seen))
                }
                _ => None,
            })?
            .ok_or("nothing says how open the pane is")?;
        let own = self
            .only(|m, v| match m.made_by(v)? {
                Op::Select(c, lit, solid) => {
                    let two = m.both(*c)?;
                    let between = two.iter().any(|v| over(m, *v, 0.09803922)) && two.iter().any(|v| under(m, *v, 0.1764706));
                    let Op::Bin(Bin::Add, a, b) = m.made_by(*lit)? else { return None };
                    let more = |k: V, x: V| m.f32_value(k) == Some(0.4) && x == *solid;
                    (between && (more(*a, *b) || more(*b, *a))).then_some(v)
                }
                _ => None,
            })?
            .ok_or("the pane has no light of its own")?;
        Ok(Curve { pane, most, kind, seen, light, open, own })
    }

    /// The read of the pane's picture its value comes from. (One of the ways to it may be a read of a blurred level.)
    fn pane_read(&self, pane: V) -> Result<V, Why> {
        let (mut open, mut seen, mut reads) = (vec![pane], Vec::new(), Vec::new());
        while let Some(v) = open.pop() {
            if seen.contains(&v) {
                continue;
            }
            seen.push(v);
            match self.made_by(v) {
                Some(Op::Phi(ways)) => open.extend(ways.iter().map(|w| w.0)),
                Some(&Op::Extract(from, 3)) if matches!(self.dx_call(from), Some((60, _))) => reads.push(v),
                _ => {}
            }
        }
        match reads[..] {
            [one] => Ok(one),
            _ => Err("the pane's value does not come from one picture"),
        }
    }

    /// The same picture read at each of the places.
    fn four_places(&mut self, value: V) -> Result<Vec<V>, Why> {
        let Some(&Op::Extract(read, part)) = self.made_by(value) else { return Err("no read") };
        let Some(Op::Call(sample, args)) = self.made_by(read).cloned() else { return Err("no read") };
        let (f32t, texel) = (self.float(), self.type_of(read));
        let mut here = self.behind(value)?;
        let steps = [args[3], args[4]].map(|along| [83, 84].map(|code| self.dx(&mut here, "unary.f32", code, &[along])));
        let mut out = Vec::new();
        for [x, y] in PLACES {
            let mut args = args.clone();
            for (n, [across, down]) in steps.iter().enumerate() {
                let [x, y] = [x, y].map(|k| self.f32(k.to_bits()));
                let there = self.dx(&mut here, "tertiary.f32", 46, &[*down, y, args[3 + n]]);
                args[3 + n] = self.dx(&mut here, "tertiary.f32", 46, &[*across, x, there]);
            }
            let read = self.put(&mut here, texel, Op::Call(sample, args));
            out.push(self.put(&mut here, f32t, Op::Extract(read, part)));
        }
        Ok(out)
    }

    /// A value where it can be read: itself where it is there already, or made again from what is.
    fn bring(&mut self, here: &mut Here, v: V, tree: &Tree, deep: u32) -> Result<V, Why> {
        let V::Inst(i) = v else { return Ok(v) };
        let (block, at) = self.place_of(v).ok_or("a value without a place")?;
        if if block == here.block { at <= here.at } else { tree.dominates(block, here.block) } {
            return Ok(v);
        }
        let mut again = self.insts[i as usize].clone();
        let pure = match &again.op {
            Op::Bin(..) | Op::Cast(..) | Op::Cmp(..) | Op::Select(..) | Op::Extract(..) => true,
            // A view, a constant buffer's row, and what only reckons.
            Op::Call(f, _) => self.funcs[*f as usize].attr == Some(Attr::ReadNone) || matches!(self.dx_call(v), Some((59 | 216 | 217 | 218, _))),
            _ => false,
        };
        if !pure || deep > 12 {
            return Err("a value that is not there");
        }
        let mut reads = Vec::new();
        for_each_operand(&again.op, |v| reads.push(v));
        let mut brought = Vec::new();
        for v in reads {
            brought.push(self.bring(here, v, tree, deep + 1)?);
        }
        let mut next = brought.into_iter();
        map_operands(&mut again.op, |v| *v = next.next().unwrap_or(*v));
        Ok(self.put(here, again.ty, again.op))
    }

    /// A line's block, and the first place behind it there.
    fn place_of(&self, v: V) -> Option<(usize, usize)> {
        let V::Inst(i) = v else { return None };
        self.blocks.iter().enumerate().find_map(|(n, b)| {
            if b.phis.contains(&i) { Some((n, 0)) } else { b.body.iter().position(|x| *x == i).map(|at| (n, at + 1)) }
        })
    }

    fn behind(&self, v: V) -> Result<Here, Why> {
        self.place_of(v).map(|(block, at)| Here { block, at }).ok_or("a line without a place")
    }

    fn before(&self, line: u32) -> Result<Here, Why> {
        self.behind(V::Inst(line)).map(|h| Here { at: h.at.saturating_sub(1), ..h })
    }

    fn put(&mut self, here: &mut Here, ty: Ty, op: Op) -> V {
        let i = self.insts.len() as u32;
        self.insts.push(Inst { ty, op });
        self.blocks[here.block].body.insert(here.at, i);
        here.at += 1;
        V::Inst(i)
    }

    /// A call of `dx.op` that reckons with floats.
    fn dx(&mut self, here: &mut Here, name: &str, code: u32, args: &[V]) -> V {
        let f32t = self.float();
        let V::Func(f) = self.dx_function(name, f32t, args) else { unreachable!() };
        let mut all = vec![self.i32(code)];
        all.extend(args);
        self.put(here, f32t, Op::Call(f, all))
    }

    /// What `find` finds in the program's lines, if it is one thing alone.
    fn only<T: PartialEq>(&self, find: impl Fn(&Self, V) -> Option<T>) -> Result<Option<T>, Why> {
        let mut one = None;
        for &i in self.blocks.iter().flat_map(|b| b.phis.iter().chain(&b.body)) {
            if let Some(found) = find(self, V::Inst(i)) {
                if one.as_ref().is_some_and(|o| *o != found) {
                    return Err("more than one of what should be alone");
                }
                one = Some(found);
            }
        }
        Ok(one)
    }

    /// The one value of a kind that `v` is, or is chosen from.
    fn one_way(&self, v: V, is: impl Fn(&Self, V) -> bool) -> Option<V> {
        let (mut open, mut found) = (vec![v], None);
        while let Some(v) = open.pop() {
            if is(self, v) {
                if found.is_some_and(|f| f != v) {
                    return None;
                }
                found = Some(v);
            } else if let Some(&Op::Select(_, a, b)) = self.made_by(v) {
                open.extend([a, b]);
            }
        }
        found
    }

    fn product(&self, v: V) -> Option<[V; 2]> {
        match self.made_by(v)? {
            Op::Bin(Bin::Mul | Bin::ExactMul, a, b) if self.is_float(v) => Some([*a, *b]),
            _ => None,
        }
    }

    /// The pixel whose middle this is.
    fn middle(&self, v: V) -> Option<V> {
        let Op::Bin(Bin::Add | Bin::ExactAdd, a, b) = self.made_by(v)? else { return None };
        let pixel = |half: V, of: V| match self.made_by(of)? {
            Op::Cast(Cast::UiToFp, pixel) if self.f32_value(half) == Some(0.5) => Some(*pixel),
            _ => None,
        };
        pixel(*a, *b).or_else(|| pixel(*b, *a))
    }

    fn both(&self, v: V) -> Option<[V; 2]> {
        match self.made_by(v)? {
            Op::Bin(Bin::And, a, b) => Some([*a, *b]),
            _ => None,
        }
    }

    /// The lesser and the greater, where this asks whether one float is below another.
    fn less(&self, v: V) -> Option<[V; 2]> {
        match self.made_by(v)? {
            Op::Cmp(pred::OLT, a, b) => Some([*a, *b]),
            Op::Cmp(pred::OGT, a, b) => Some([*b, *a]),
            _ => None,
        }
    }
}

/// What the rules and their tests read a program with.
impl Module {
    fn made_by(&self, v: V) -> Option<&Op> {
        match v {
            V::Inst(i) => Some(&self.insts[i as usize].op),
            _ => None,
        }
    }

    fn is_float(&self, v: V) -> bool {
        self.types[self.type_of(v).0 as usize] == TypeDef::Float
    }

    /// A call of `dx.op`: its number, and all it is given (that number first).
    fn dx_call(&self, v: V) -> Option<(i64, &[V])> {
        match self.made_by(v)? {
            Op::Call(_, args) => Some((self.int_value(*args.first()?)?, args)),
            _ => None,
        }
    }

    fn dx_function(&mut self, name: &str, ret: Ty, args: &[V]) -> V {
        let number = self.int(32);
        if let Some(f) = self.existing_dx_op(name, ret, number, args) {
            return f;
        }
        let mut params = vec![number];
        params.extend(args.iter().map(|a| self.type_of(*a)));
        let ty = self.func_ty(ret, params);
        self.function(&format!("dx.op.{name}"), ty, Some(Attr::ReadNone), false)
    }

    /// A call at the end of a block.
    #[cfg(test)]
    fn dx_op(&mut self, block: usize, name: &str, ret: Ty, code: u32, args: &[V]) -> V {
        let f = self.dx_function(name, ret, args);
        let mut all = vec![self.i32(code)];
        all.extend(args);
        self.call(block, f, all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dx(m: &mut Module, name: &str, ret: Ty, code: u32, args: &[V]) -> V {
        m.dx_op(0, name, ret, code, args)
    }

    /// What a value is, where `known` says what the program's own inputs are. Every float is one of 32 bits, as the card has it.
    fn worked_out(m: &Module, v: V, known: &dyn Fn(V) -> Option<f64>) -> f64 {
        if let Some(x) = known(v) {
            return x;
        }
        if let Some(x) = m.f32_value(v) {
            return x.into();
        }
        if let Some(x) = m.int_value(v) {
            return x as f64;
        }
        let of = |v: V| worked_out(m, v, known);
        let short = |x: f64| f64::from(x as f32);
        let V::Inst(id) = v else { panic!("{v:?} is not known here") };
        match &m.insts[id as usize].op {
            Op::Bin(Bin::Add | Bin::ExactAdd, a, b) => if m.is_float(v) { short(of(*a) + of(*b)) } else { of(*a) + of(*b) },
            Op::Bin(Bin::Sub, a, b) => short(of(*a) - of(*b)),
            Op::Bin(Bin::Mul | Bin::ExactMul, a, b) => short(of(*a) * of(*b)),
            Op::Bin(Bin::SDiv, a, b) => short(of(*a) / of(*b)),
            Op::Bin(Bin::Or, a, b) => (of(*a) != 0.0 || of(*b) != 0.0).into(),
            Op::Bin(Bin::Xor, a, b) => ((of(*a) != 0.0) != (of(*b) != 0.0)).into(),
            Op::Bin(Bin::And, a, b) => (of(*a) as i64 & of(*b) as i64) as f64,
            Op::Cast(Cast::UiToFp, a) => short(of(*a)),
            Op::Cast(Cast::ZExt, a) => of(*a),
            Op::Cast(Cast::FpToUi, a) => of(*a).trunc(),
            Op::Cmp(p, a, b) => {
                let (a, b) = (of(*a), of(*b));
                let is = match *p {
                    pred::OLT => a < b,
                    pred::OGT => a > b,
                    pred::OGE => a >= b,
                    pred::OEQ | pred::EQ => a == b,
                    pred::NE => a != b,
                    pred::IULT => a < b,
                    p => panic!("compare {p}"),
                };
                is.into()
            }
            Op::Select(c, a, b) => if of(*c) != 0.0 { of(*a) } else { of(*b) },
            Op::Call(..) => {
                let (code, args) = m.dx_call(v).unwrap();
                match code {
                    7 => of(args[1]).clamp(0.0, 1.0),
                    28 => of(args[1]).ceil(),
                    52 => f64::from((of(args[3]) as u32 >> of(args[2]) as u32) & ((1 << of(args[1]) as u32) - 1)),
                    46 => short(of(args[1]) * of(args[2]) + of(args[3])),
                    code => panic!("dx.op {code}"),
                }
            }
            op => panic!("{op:?}"),
        }
    }

    struct Water {
        m: Module,
        pixel: V,
        one: V,
        cells: V,
    }

    /// A product as the translation writes it for some cards: nought times anything is nought.
    fn product(m: &mut Module, block: usize, a: V, b: V, guarded: bool) -> V {
        let x = m.bin(block, Bin::Mul, a, b);
        if !guarded {
            return x;
        }
        let nought = m.f32(0);
        let [a, b] = [a, b].map(|v| m.cmp(block, pred::OEQ, v, nought));
        let none = m.bin(block, Bin::Or, a, b);
        m.select(block, none, nought, x)
    }

    /// The write of one of the water programs: the cell a pixel lies in, behind the selects the translation leaves around it.
    fn water(dry: bool, guarded: bool) -> Water {
        let mut m = Module::default();
        let (void, i32t, f32t) = (m.void(), m.int(32), m.float());
        let b = m.new_block();
        let handle = m.named_struct("dx.types.Handle", vec![i32t]);
        let h = m.undef(handle);
        let zero = m.i32(0);
        let pixel = dx(&mut m, "threadId.i32", i32t, 93, &[zero]);
        let one = dx(&mut m, "loadInput.f32", f32t, 4, &[zero]);
        let one_ = m.i32(1);
        let cells = dx(&mut m, "loadInput.f32", f32t, 4, &[one_]);
        let (half, nought) = (m.f32(0.5f32.to_bits()), m.f32(0));
        let as_float = m.cast(b, Cast::UiToFp, pixel, f32t);
        let middle = m.bin(b, Bin::Add, as_float, half);
        let place = m.bin(b, Bin::Mul, one, middle);
        let is_dry = m.cmp(b, pred::OEQ, one, nought);
        let place = if dry { m.select(b, is_dry, nought, place) } else { place };
        let across = product(&mut m, b, cells, place, guarded);
        let cell = m.cast(b, Cast::FpToUi, across, i32t);
        let cell = m.select(b, is_dry, zero, cell);
        let (undef, all, slice) = (m.undef(i32t), m.i8(15), m.i32(7));
        m.dx_op(b, "textureStore.f32", void, 67, &[h, cell, cell, slice, one, one, one, nought, all]);
        // What a pixel of the picture gets stays a write of one.
        m.dx_op(b, "textureStore.f32", void, 67, &[h, pixel, pixel, undef, one, one, one, nought, all]);
        m.terminate(b, Term::Ret);
        Water { m, pixel, one, cells }
    }

    fn writes(m: &Module) -> Vec<Vec<V>> {
        let of = |i: &u32| m.dx_call(V::Inst(*i)).filter(|c| c.0 == 67).map(|c| c.1.to_vec());
        m.blocks.iter().flat_map(|b| b.body.iter().filter_map(of)).collect()
    }

    /// Each cell gets what one group wrote, and no other's: none keeps the thin mist of the frame before, and nobody races.
    #[test]
    fn every_cell_of_the_water_is_written_and_by_one_group() {
        for (dry, guarded) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut w = water(dry, guarded);
            assert_eq!(w.m.fill_water_cells(), Ok(1));
            assert_eq!(w.m.ssa_check(), Ok(()));
            let all = writes(&w.m);
            assert_eq!(all.len(), 5, "four in the volume, and the picture's own");
            let into: Vec<&Vec<V>> = all.iter().filter(|a| w.m.int_value(a[4]) == Some(7)).collect();
            assert_eq!(into.len(), 4);
            for (pixels, cells) in [(1280, 214), (720, 120), (960, 160), (540, 90), (1920, 320), (1707, 285), (853, 143), (1280, 160)] {
                for axis in [2, 3] {
                    let mut by = vec![Vec::new(); cells as usize];
                    for group in 0..u32::div_ceil(pixels, 8) {
                        // Any pixel of the group may be the one that writes.
                        let of = |pixel: u32| {
                            let known = |v: V| match v {
                                v if v == w.pixel => Some(f64::from(pixel)),
                                v if v == w.one => Some((1.0 / pixels as f32).into()),
                                v if v == w.cells => Some(f64::from(cells)),
                                _ => None,
                            };
                            let mut cells: Vec<u32> = into.iter().map(|a| worked_out(&w.m, a[axis], &known) as u32).collect();
                            cells.sort_unstable();
                            cells.dedup();
                            cells
                        };
                        let written = of(group * 8);
                        assert_eq!(written, of((group * 8 + 5).min(pixels - 1)), "{pixels} {cells} {group}");
                        written.into_iter().filter(|&c| c < cells).for_each(|c| by[c as usize].push(group));
                    }
                    assert!(by.iter().all(|g| g.len() == 1), "{pixels} pixels, {cells} cells: {by:?}");
                }
            }
        }
    }

    #[test]
    fn water_that_is_worked_out_another_way_is_left_alone() {
        let mut w = water(false, false);
        // Another number than the middle of a pixel.
        let quarter = w.m.f32(0.25f32.to_bits());
        let half = w.m.f32(0.5f32.to_bits());
        w.m.replace_const(half, quarter);
        let before = w.m.write();
        assert!(!w.m.water_rule().is_ok());
        assert_eq!(w.m.write(), before);
    }

    struct Window {
        m: Module,
        /// What is multiplied in the end: the curtain's light, how open the pane is, and its own light.
        ends: [V; 3],
        read: V,
        uv: [V; 2],
        kind: V,
        most: V,
        frosted: Option<V>,
        frost: V,
        seen: V,
        pane: V,
    }

    /// What a window program does with a pane. `held`: its value is held between 0 and 1. `frosted`: it may come from a blurred level instead.
    fn window(held: bool, frosted: bool, guarded: bool) -> Window {
        let mut m = Module::default();
        let (i32t, f32t, void) = (m.int(32), m.float(), m.void());
        let handle = m.named_struct("dx.types.Handle", vec![i32t]);
        let res = m.named_struct("dx.types.ResRet.f32", vec![f32t, f32t, f32t, f32t, i32t]);
        let row_ty = m.named_struct("dx.types.CBufRet.f32", vec![f32t; 4]);
        let b = m.new_block();
        let f = |m: &mut Module, x: f32| m.f32(x.to_bits());
        let h = m.undef(handle);
        let input = |m: &mut Module, n: u32, ty: Ty, name: &str| {
            let n = m.i32(n);
            m.dx_op(b, name, ty, 4, &[n])
        };
        let uv = [input(&mut m, 0, f32t, "loadInput.f32"), input(&mut m, 1, f32t, "loadInput.f32")];
        let blurred = input(&mut m, 2, f32t, "loadInput.f32");
        let facing = input(&mut m, 3, f32t, "loadInput.f32");
        let kind_of = input(&mut m, 4, f32t, "loadInput.f32");
        let frost_of = input(&mut m, 5, f32t, "loadInput.f32");
        let (uf, ui, zero) = (m.undef(f32t), m.undef(i32t), m.i32(0));
        let nought = f(&mut m, 0.0);
        let one = f(&mut m, 1.0);
        let texel = m.dx_op(b, "sample.f32", res, 60, &[h, h, uv[0], uv[1], uf, uf, zero, zero, ui, uf]);
        let read = m.extract(b, texel, 3);
        let kind = m.cmp(b, pred::OEQ, kind_of, one);
        let frost = m.cmp(b, pred::OEQ, frost_of, one);
        let (mut at, mut pane) = (b, read);
        if frosted {
            let (other, join) = (m.new_block(), m.new_block());
            m.terminate(b, Term::CondBr(frost, other, join));
            m.terminate(other, Term::Br(join));
            pane = m.phi(join, f32t);
            m.set_phi(pane, vec![(read, b), (blurred, other)]);
            at = join;
        }
        if held {
            pane = m.dx_op(at, "unary.f32", f32t, 7, &[pane]);
        }
        let limit = f(&mut m, 0.15686275);
        let known = m.cmp(at, pred::OGT, limit, pane);
        let some = m.cmp(at, pred::OLT, nought, pane);
        let thin_is = m.bin(at, Bin::And, known, some);
        let k = f(&mut m, 6.375);
        let x = m.bin(at, Bin::Mul, k, pane);
        let x = m.dx_op(at, "unary.f32", f32t, 7, &[x]);
        let k = f(&mut m, -0.9);
        let thin = m.dx_op(at, "tertiary.f32", f32t, 46, &[k, x, one]);
        let thick_is = m.cmp(at, pred::OLT, limit, pane);
        let truth = m.bool(true);
        let not_thin = m.bin(at, Bin::Xor, thin_is, truth);
        let thick_is = m.bin(at, Bin::And, thick_is, not_thin);
        let k = f(&mut m, -0.15686275);
        let x = m.bin(at, Bin::Add, k, pane);
        let k = f(&mut m, 1.1860465);
        let x = m.bin(at, Bin::Mul, k, x);
        let x = m.dx_op(at, "unary.f32", f32t, 7, &[x]);
        let (k, k2) = (f(&mut m, -0.1), f(&mut m, 0.1));
        let thick = m.dx_op(at, "tertiary.f32", f32t, 46, &[x, k, k2]);
        let y = m.select(at, thin_is, thin, one);
        let through = m.select(at, thick_is, thick, y);
        let k = f(&mut m, 0.05);
        let is = m.cmp(at, pred::OLT, k, pane);
        let curtained = m.bin(at, Bin::And, is, kind);
        let (with, without, end) = (m.new_block(), m.new_block(), m.new_block());
        m.terminate(at, Term::CondBr(curtained, with, without));
        let (base, more) = (m.i32(22), m.i32(3));
        let row = m.bin(with, Bin::Add, base, more);
        let row = m.dx_op(with, "cbufferLoadLegacy.f32", row_ty, 59, &[h, row]);
        let most = m.extract(with, row, 1);
        let covered = product(&mut m, with, most, through, guarded);
        m.terminate(with, Term::Br(end));
        m.terminate(without, Term::Br(end));
        let light = m.phi(end, f32t);
        m.set_phi(light, vec![(one, without), (covered, with)]);
        let x = m.bin(end, Bin::Sub, one, pane);
        let x = m.dx_op(end, "unary.f32", f32t, 7, &[x]);
        let seen = m.cmp(end, pred::OLT, nought, facing);
        let open = m.select(end, seen, x, nought);
        let k = f(&mut m, -0.19607);
        let x = m.bin(end, Bin::Add, k, pane);
        let k = f(&mut m, 1.2438895);
        let x = m.bin(end, Bin::Mul, k, x);
        let solid = m.dx_op(end, "unary.f32", f32t, 7, &[x]);
        let k = f(&mut m, 0.1764706);
        let below = m.cmp(end, pred::OGT, k, pane);
        let k = f(&mut m, 0.09803922);
        let above = m.cmp(end, pred::OLT, k, pane);
        let k = f(&mut m, 0.4);
        let lit = m.bin(end, Bin::Add, k, solid);
        let between = m.bin(end, Bin::And, above, below);
        let own = m.select(end, between, lit, solid);
        let last = m.new_block();
        m.terminate(end, Term::Br(last));
        let ends = [light, open, own].map(|v| m.bin(last, Bin::Mul, v, one));
        let id = m.i32(0);
        for v in ends {
            m.dx_op(last, "storeOutput.f32", void, 5, &[id, v]);
        }
        m.terminate(last, Term::Ret);
        Window { m, ends, read, uv, kind, most, frosted: frosted.then_some(blurred), frost, seen, pane }
    }

    const MOST: f64 = 0.7;

    /// The game's curve, for one value of a pane: the room's light, and that part of it in whose place the pane's own light is seen.
    fn curve(pane: f64, kind: bool) -> [f64; 3] {
        let sat = |x: f64| x.clamp(0.0, 1.0);
        let through = if pane < 0.15686275 { 1.0 - 0.9 * sat(6.375 * pane) } else { 0.1 - 0.1 * sat(1.1860465 * (pane - 0.15686275)) };
        let curtain = if pane > 0.05 && kind { MOST * through } else { 1.0 };
        let solid = sat(1.2438895 * (pane - 0.19607));
        let own = if pane > 0.09803922 && pane < 0.1764706 { solid + 0.4 } else { solid };
        let open = sat(1.0 - pane);
        [curtain * open, curtain * open * own, open]
    }

    const PLACES: [[f64; 2]; 4] = [[-0.125, -0.375], [0.375, -0.125], [0.125, 0.375], [-0.375, 0.125]];

    /// What the program multiplies in the end, where the pane's picture is `pane` and one pixel is 0.01 wide and 0.02 high in it.
    fn lit(w: &Window, pane: &dyn Fn(f64, f64) -> f64, kind: bool, frost: bool, seen: bool) -> [f64; 3] {
        let at = [0.3, 0.6];
        let m = &w.m;
        let known = |v: V| known_in(w, v, pane, kind, frost, seen, at);
        w.ends.map(|v| worked_out(m, v, &known))
    }

    fn known_in(w: &Window, v: V, pane: &dyn Fn(f64, f64) -> f64, kind: bool, frost: bool, seen: bool, at: [f64; 2]) -> Option<f64> {
        let m = &w.m;
        let again = |v: V| worked_out(m, v, &|v| known_in(w, v, pane, kind, frost, seen, at));
        if v == w.kind { return Some(kind.into()) }
        if v == w.frost { return Some(frost.into()) }
        if v == w.seen { return Some(seen.into()) }
        if v == w.most { return Some(MOST) }
        if v == w.uv[0] { return Some(at[0]) }
        if v == w.uv[1] { return Some(at[1]) }
        if Some(v) == w.frosted { return Some(0.12) }
        let V::Inst(id) = v else { return None };
        match &m.insts[id as usize].op {
            // One way in for a frosted pane or another for a clear one; a curtain or none.
            Op::Phi(ways) => Some(if ways.iter().any(|x| x.0 == w.read) {
                again(ways[usize::from(frost)].0)
            } else {
                let pane = again(w.pane);
                again(ways[usize::from(pane > f64::from(0.05f32) && kind)].0)
            }),
            Op::Extract(from, n) => match m.dx_call(*from).unwrap() {
                (59, _) => Some(MOST),
                (60, args) => { assert_eq!(*n, 3); Some(pane(again(args[3]), again(args[4]))) }
                other => panic!("{other:?}"),
            },
            Op::Call(..) => match m.dx_call(v).unwrap() {
                (83, args) => Some(if args[1] == w.uv[0] { 0.01 } else { 0.0 }),
                (84, args) => Some(if args[1] == w.uv[1] { 0.02 } else { 0.0 }),
                _ => None,
            },
            _ => None,
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 2e-5
    }

    /// The room's light, the pane's own and how open it is are the means of the game's curve at four places of the pixel.
    #[test]
    fn a_window_is_the_mean_of_four_places() {
        // Slats half a pixel apart: the middle of the pixel says "open" or "shut", and nothing of both.
        let slats = |x: f64, y: f64| if ((x / 0.005).floor() + (y / 0.01).floor()) as i64 % 2 == 0 { 0.9 } else { 0.02 };
        let slope = |x: f64, y: f64| (8.0 * (x - 0.29) + 3.0 * (y - 0.58)).clamp(0.0, 1.0);
        for (held, frosted, guarded) in [(false, false, false), (true, false, false), (false, true, false), (true, false, true)] {
            let mut w = window(held, frosted, guarded);
            assert_eq!(w.m.ssa_check(), Ok(()));
            assert_eq!(w.m.steady_windows(), Ok(()));
            assert_eq!(w.m.ssa_check(), Ok(()), "{held} {frosted}");
            for pane in [&slats as &dyn Fn(f64, f64) -> f64, &slope] {
                for kind in [false, true] {
                    let all = PLACES.map(|[x, y]| curve(pane(0.3 + 0.01 * x, 0.6 + 0.02 * y), kind));
                    let mean = |n: usize| all.iter().map(|c| c[n]).sum::<f64>() / 4.0;
                    let [light, open, own] = lit(&w, pane, kind, false, true);
                    assert!(close(light * open, mean(0)), "{held} {frosted} {kind}: {} and not {}", light * open, mean(0));
                    assert!(close(light * open * own, mean(1)), "{} and not {}", light * open * own, mean(1));
                    assert!(close(open, mean(2)));
                }
            }
        }
    }

    #[test]
    fn a_pane_that_is_the_same_all_over_a_pixel_looks_as_it_did() {
        for value in [0.0, 0.03, 0.08, 0.12, 0.16, 0.2, 0.5, 0.97] {
            for (kind, seen) in [(true, true), (false, true), (true, false)] {
                let pane = move |_: f64, _: f64| f64::from(value as f32);
                let before = lit(&window(false, false, false), &pane, kind, false, seen);
                let mut w = window(false, false, false);
                w.m.steady_windows().unwrap();
                let after = lit(&w, &pane, kind, false, seen);
                let products = |[a, b, c]: [f64; 3]| [a * b, a * b * c, b];
                let (before, after) = (products(before), products(after));
                assert!((0..3).all(|n| close(before[n], after[n])), "{value} {kind} {seen}: {before:?} {after:?}");
            }
        }
    }

    #[test]
    fn a_frosted_pane_keeps_its_blurred_value() {
        let pane = |x: f64, _: f64| if x < 0.3 { 0.9 } else { 0.0 };
        let mut w = window(false, true, false);
        w.m.steady_windows().unwrap();
        let [light, open, own] = lit(&w, &pane, true, true, true);
        let as_it_was = curve(0.12, true);
        assert!(close(light * open, as_it_was[0]) && close(light * open * own, as_it_was[1]) && close(open, as_it_was[2]));
    }

    #[test]
    fn a_program_without_the_curve_is_left_alone() {
        let mut w = water(false, false);
        let before = w.m.write();
        assert!(!w.m.window_rule().is_ok());
        assert_eq!(w.m.write(), before);
    }

    /// The words a reflected ray's program is told by: whether the surface is marked, whether it is one of the two kinds that look as often as they
    /// are told, and the counts of holes. What comes of it: through how many a ray goes, whether it looks, and what else reads the mark.
    fn rays() -> (Module, [V; 5], [V; 3]) {
        let mut m = Module::default();
        let i32t = m.int(32);
        let b = m.new_block();
        let input = |m: &mut Module, n: u32, ty: Ty, name: &str| {
            let n = m.i32(n);
            m.dx_op(b, name, ty, 4, &[n])
        };
        let word = input(&mut m, 0, i32t, "loadInput.i32");
        let [near, far] = [1, 2].map(|n| input(&mut m, n, i32t, "loadInput.i32"));
        let [kind, other] = [3, 4].map(|n| input(&mut m, n, i32t, "loadInput.i32"));
        let zero = m.i32(0);
        let is_kind = m.cmp(b, pred::NE, kind, zero);
        let said = m.select(b, is_kind, near, far);
        let (low, mark, one) = (m.i32(255), m.i32(1 << 27), m.i32(1));
        let few = m.bin(b, Bin::And, said, low);
        let place = m.i32(27);
        let marked = m.dx_op(b, "tertiary.i32", i32t, 52, &[one, place, word]);
        let flag = m.bin(b, Bin::And, mark, word);
        let gate = m.cmp(b, pred::EQ, one, marked);
        let unmarked = m.cmp(b, pred::EQ, zero, flag);
        let either = m.bin(b, Bin::Or, is_kind, is_kind);
        let stays = m.bin(b, Bin::Or, unmarked, either);
        let none = m.cmp(b, pred::IULT, few, one);
        let stays = m.bin(b, Bin::Or, stays, none);
        let count = m.select(b, stays, few, one);
        let is_other = m.cmp(b, pred::NE, zero, other);
        let looks = m.bin(b, Bin::And, is_other, gate);
        m.terminate(b, Term::Ret);
        (m, [word, near, far, kind, other], [count, looks, flag])
    }

    #[test]
    fn every_ray_looks_for_holes_where_the_count_says_so() {
        let (before, ins, outs) = rays();
        let (mut after, ..) = rays();
        assert_eq!(after.holes_rule(), Ok(()));
        let of = |m: &Module, given: [u32; 5]| {
            let known = |v: V| ins.iter().position(|i| *i == v).map(|n| f64::from(given[n]));
            outs.map(|v| worked_out(m, v, &known) as u32)
        };
        for (mark, kind, other) in [0, 1, 2, 3, 4, 5, 6, 7].map(|n| (n & 1, n >> 1 & 1, n >> 2)) {
            for count in [0u32, 1, 3, 8] {
                let given = |count: u32| [mark << 27, count, count, kind, other];
                assert_eq!(of(&after, given(count)), of(&before, given(count)), "without the bit all is as it was");
                assert_eq!(of(&after, given(0x80 | count)), [count, other, mark << 27], "{mark} {kind} {other} {count}");
            }
        }
    }

    #[test]
    fn a_program_without_rays_keeps_its_counts() {
        let mut w = water(false, false);
        let before = w.m.write();
        assert!(w.m.holes_rule().is_err());
        assert_eq!(w.m.write(), before);
    }
}
