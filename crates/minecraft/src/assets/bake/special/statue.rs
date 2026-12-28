use super::*;

// static atlas layout adapted from Deepslate SpecialRenderer, see DEEPSLATE-LICENSE
impl Frame {
    pub(super) fn statue(self, baker: &mut Baker<'_>, state: &State) -> Result<()> {
        let stage = state
            .id()
            .trim_start_matches("waxed_")
            .trim_end_matches("copper_golem_statue")
            .trim_end_matches('_');
        let skin = if stage.is_empty() {
            "copper_golem".into()
        } else if baker.atlas.data.version().data() >= 4786 {
            format!("copper_golem_{stage}")
        } else {
            format!("{stage}_copper_golem")
        };
        let paint = baker.paint(&format!("entity/copper_golem/{skin}"))?;
        let faces = &mut baker.faces;
        let pose = state.property("copper_golem_pose");
        let body = match pose {
            "sitting" => self.at([0., -5., -2.], Mat3::IDENTITY),
            "running" => self.at([0., 0., 1.], Mat3::from_rotation_x(0.10)),
            _ => self,
        };
        body.skin(
            faces,
            [-4., 5., -3.],
            [4., 11., 3.],
            paint,
            [0., 15.],
            [8., 6., 6.],
        );
        let head = match pose {
            "sitting" => self.at([0., -4., 0.], Mat3::IDENTITY),
            "running" => self.at([0., 0., 2.], Mat3::IDENTITY),
            _ => self,
        };
        for (lo, hi, uv) in [
            ([-4., 11., -5.], [4., 16., 5.], [0., 0.]),
            ([-1., 10., 4.], [1., 13., 6.], [56., 0.]),
            ([-1., 16., -1.], [1., 20., 1.], [37., 8.]),
            ([-2., 20., -2.], [2., 24., 2.], [37., 0.]),
        ] {
            head.skin(
                faces,
                lo,
                hi,
                paint,
                uv,
                (Vec3::from(hi) - Vec3::from(lo)).to_array(),
            );
        }
        for (side, arm_u, leg_u) in [(-1., 36., 0.), (1., 50., 16.)] {
            let (arm, leg) = match pose {
                "sitting" => (
                    self.at([5.5 * side, 6., -1.], Mat3::from_rotation_x(-1.09)),
                    self.at([2. * side, 2., 1.], Mat3::from_rotation_x(-FRAC_PI_2)),
                ),
                "running" => (
                    self.at([5.5 * side, 10., 2.], Mat3::from_rotation_x(-0.96 * side)),
                    self.at([2. * side, 5., 1.], Mat3::from_rotation_x(0.83 * side)),
                ),
                "star" => (
                    self.at([5. * side, 10., 0.], Mat3::from_rotation_z(1.92 * side)),
                    self.at([2. * side, 5.5, 0.], Mat3::from_rotation_z(0.26 * side)),
                ),
                _ => (
                    self.at([5.5 * side, 10., 0.], Mat3::IDENTITY),
                    self.at([2. * side, 5., 0.], Mat3::IDENTITY),
                ),
            };
            arm.skin(
                faces,
                [-1.5, -8., -2.],
                [1.5, 2., 2.],
                paint,
                [arm_u, 16.],
                [3., 10., 4.],
            );
            leg.skin(
                faces,
                [-2., -5., -2.],
                [2., 0., 2.],
                paint,
                [leg_u, 27.],
                [4., 5., 4.],
            );
        }
        Ok(())
    }
}
