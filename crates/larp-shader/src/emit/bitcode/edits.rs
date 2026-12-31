// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes to a translated program that need its finished form, by the program's hash (`by_hash::Lowering`).
//!
//! After LarpSandwich Native by MochaMishu (GPL-3.0-or-later), `tools/pack/src/changes/water.rs`, which makes them in the text of
//! a finished program. Here they are made in the translator's own module, for both versions. A rule that does not find exactly what it knows says
//! so and changes nothing (`Module::checked_rewrite` takes back what does not check out).
use super::*;

type Why = &'static str;

/// How many pixels a group of the water programs is wide and high.
const GROUP: u32 = 8;

/// Where the next line goes: before line `at` of a block's body.
#[derive(Clone, Copy)]
struct Here {
    block: usize,
    at: usize,
}

impl Module {
    pub(crate) fn water_rule(&mut self) -> Result<(), Why> {
        self.checked(|m| m.fill_water_cells().map(|_| ()))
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
}
