use super::*;

// texture positions refer to pixels in the selected Java client files
impl Frame {
    pub(in super::super) fn head(self, baker: &mut Baker<'_>, state: &State) -> Result<bool> {
        let id = state.id();
        let kind = id
            .trim_end_matches("_skull")
            .trim_end_matches("_head")
            .trim_end_matches("_wall");
        let skin = match kind {
            "skeleton" => "skeleton/skeleton",
            "wither_skeleton" => "skeleton/wither_skeleton",
            "zombie" => "zombie/zombie",
            "creeper" => "creeper/creeper",
            "player" => "player/wide/steve",
            "piglin" => "piglin/piglin",
            "dragon" => "enderdragon/dragon",
            _ => return Ok(false),
        };
        let tex = baker.paint(&format!("entity/{skin}"))?;
        let frame = if id.contains("_wall_") {
            self.at(
                if kind == "dragon" {
                    [0., 2., -3.5]
                } else {
                    [0., 4., -4.]
                },
                Mat3::IDENTITY,
            )
        } else {
            self
        };
        match kind {
            "dragon" => frame.dragon(&mut baker.faces, tex),
            "piglin" => frame.piglin(&mut baker.faces, tex),
            _ => frame.skin(
                &mut baker.faces,
                [-4., 0., -4.],
                [4., 8., 4.],
                tex,
                [0., 0.],
                [8.; 3],
            ),
        }
        Ok(true)
    }

    fn piglin(self, faces: &mut Vec<Template>, tex: Paint) {
        self.skin(
            faces,
            [-5., 0., -4.],
            [5., 8., 4.],
            tex,
            [0., 0.],
            [10., 8., 8.],
        );
        self.skin(
            faces,
            [-2., 0., 4.],
            [2., 4., 5.],
            tex,
            [31., 1.],
            [4., 4., 1.],
        );
        for (side, row, x) in [(-1., 0., 39.), (1., 4., 51.)] {
            let tooth = side * 2.5;
            self.skin(
                faces,
                [tooth - 0.5, 1., 4.],
                [tooth + 0.5, 3., 5.],
                tex,
                [2., row],
                [1., 2., 1.],
            );
            let ear = self.at([side * 4.5, 6.5, -1.], Mat3::from_rotation_z(side * 0.52));
            ear.skin(
                faces,
                [-0.5, -5., -2.],
                [0.5, 0., 2.],
                tex,
                [x, 6.],
                [1., 5., 4.],
            );
        }
    }

    // static placed head, using the distinct dragon regions rather than an 8 pixel skull
    // geometry layout adapted from Deepslate SpecialRenderer, see DEEPSLATE-LICENSE
    fn dragon(self, faces: &mut Vec<Template>, tex: Paint) {
        let f = self.at([0.; 3], Mat3::IDENTITY * 0.75);
        f.skin(
            faces,
            [-8., 0., -6.],
            [8., 16., 10.],
            tex,
            [112., 30.],
            [16.; 3],
        );
        f.skin(
            faces,
            [-6., 4., 8.],
            [6., 9., 24.],
            tex,
            [176., 44.],
            [12., 5., 16.],
        );
        let hinge = f.at([0., 4., 10.], Mat3::from_rotation_x(0.20));
        hinge.skin(
            faces,
            [-6., -4., -2.],
            [6., 0., 14.],
            tex,
            [176., 65.],
            [12., 4., 16.],
        );
        for x in [-4., 4.] {
            f.skin(
                faces,
                [x - 1., 16., -2.],
                [x + 1., 20., 4.],
                tex,
                [0., 0.],
                [2., 4., 6.],
            );
            f.skin(
                faces,
                [x - 1., 9., 18.],
                [x + 1., 11., 22.],
                tex,
                [112., 0.],
                [2., 2., 4.],
            );
        }
    }
}
