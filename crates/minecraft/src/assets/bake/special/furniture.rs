use super::*;

// the bed texture wraps around the length of the mattress, with the pillow at +Z
impl Frame {
    pub(super) fn bed(self, baker: &mut Baker<'_>, state: &State, color: &str) -> Result<()> {
        let tex = baker.paint(&format!("entity/bed/{color}"))?;
        let head = state.property("part") == "head";
        let (row, end, z) = if head { (6., 6., 5.) } else { (28., 22., -8.) };
        let faces = &mut baker.faces;
        let lo = Vec3::new(-8., 3., -8.);
        let hi = Vec3::new(8., 9., 8.);
        for (dir, rect) in [
            (2, [28., row, 16., 16.]),
            (3, [6., row + 16., 16., -16.]),
            (4, [end, row, 16., -6.]),
            (5, [end, row, 16., -6.]),
        ] {
            self.quad(faces, face(lo, hi, dir), tex.rect(rect));
        }
        // across the narrow strips the edge next to the pillow touches the top
        for (sign, x) in [(1., 0.), (-1., 22.)] {
            self.quad(
                faces,
                [
                    Vec3::new(sign * 8., 6. - sign * 3., -8.),
                    Vec3::Y * sign * 6.,
                    Vec3::Z * 16.,
                ],
                tex.rect([x, row, 6., 16.]),
            );
        }
        for (x, y) in [(-8., 0.), (5., 6.)] {
            self.skin(
                faces,
                [x, 0., z],
                [x + 3., 3., z + 3.],
                tex,
                [50., y + if head { 0. } else { 12. }],
                [3.; 3],
            );
        }
        Ok(())
    }

    pub(super) fn chains(self, faces: &mut Vec<Template>, tex: Paint, attached: bool) {
        // the attached pattern joins both chains at the top, loose chains cross at each link
        for back in [0., PI] {
            if attached {
                self.at([0.; 3], Mat3::from_rotation_y(back)).panel(
                    faces,
                    [-7., 10., 0.],
                    [14., 6.],
                    tex.rect([13., 6., 14., 6.]),
                );
            } else {
                for x in [-5., 5.] {
                    for (u, angle) in [(0., -PI * 0.25), (6., PI * 0.25)] {
                        self.at([x, 10., 0.], Mat3::from_rotation_y(angle + back))
                            .panel(faces, [-1.5, 0., 0.], [3., 6.], tex.rect([u, 6., 3., 6.]));
                    }
                }
            }
        }
    }

    fn book(self, baker: &mut Baker<'_>, lectern: bool) -> Result<()> {
        let tex = baker.paint("entity/enchanting_table_book")?;
        let (origin, angle) = if lectern {
            // rest on the inclined surface of the lectern
            ([0., 16.22, 1.67], PI / 8.)
        } else {
            ([0., 16., 0.], PI / 5.)
        };
        let frame = self.at(origin, Mat3::from_rotation_x(angle));
        for (sign, left, page) in [(-1., -6., 0.), (1., 0., 12.)] {
            let half = frame.at([0.; 3], Mat3::from_rotation_z(sign * 0.16));
            let x = if sign < 0. { -5. } else { 0. };
            half.cube(
                &mut baker.faces,
                [left, -0.22, -5.],
                [left + 6., 0., 5.],
                tex.rect([page, 0., 6., 10.]),
            );
            half.at([0.; 3], Mat3::from_rotation_x(-FRAC_PI_2)).skin(
                &mut baker.faces,
                [x, -4., 0.],
                [x + 5., 4., 1.],
                tex,
                [page, 10.],
                [5., 8., 1.],
            );
        }
        Ok(())
    }

    // the bell support comes from the block model and ends at y = 13
    fn bell(self, baker: &mut Baker<'_>) -> Result<()> {
        let tex = baker.paint("entity/bell/bell_body")?;
        self.skin(
            &mut baker.faces,
            [-3., 6., -3.],
            [3., 13., 3.],
            tex,
            [0., 0.],
            [6., 7., 6.],
        );
        self.skin(
            &mut baker.faces,
            [-4., 4., -4.],
            [4., 6., 4.],
            tex,
            [0., 13.],
            [8., 2., 8.],
        );
        Ok(())
    }

    // layout adapted from Deepslate SpecialRenderer, see DEEPSLATE-LICENSE
    pub(super) fn pot(self, baker: &mut Baker<'_>) -> Result<()> {
        let side = baker
            .paint("entity/decorated_pot/decorated_pot_side")?
            .rect([1., 0., 14., 16.]);
        let base = baker.paint("entity/decorated_pot/decorated_pot_base")?;
        let faces = &mut baker.faces;
        let lo = Vec3::new(-7., 0., -7.);
        let hi = Vec3::new(7., 16., 7.);
        for dir in 0..6 {
            let paint = match dir {
                2 => base.rect([14., 13., 14., 14.]),
                3 => base.rect([0., 13., 14., 14.]),
                _ => side,
            };
            self.quad(faces, face(lo, hi, dir), paint);
        }
        // the neck has only a side strip, hidden caps would show the wrong pixels
        for (i, dir) in [4, 1, 5, 0].into_iter().enumerate() {
            self.quad(
                faces,
                face(Vec3::new(-3., 16., -3.), Vec3::new(3., 17., 3.), dir),
                base.rect([i as f32 * 6., 11., 6., 1.]),
            );
        }
        self.skin(
            faces,
            [-4., 17., -4.],
            [4., 20., 4.],
            base,
            [0., 0.],
            [8., 3., 8.],
        );
        Ok(())
    }
}

impl Baker<'_> {
    pub(in super::super) fn with_block_model(&mut self, state: &State) -> Result<()> {
        match state.id() {
            "bell" => Frame::block(state).bell(self),
            "enchanting_table" => Frame::block(state).book(self, false),
            "lectern" if state.property("has_book") == "true" => {
                Frame::block(state).book(self, true)
            }
            _ => Ok(()),
        }
    }
}
