use super::*;

// chest skins use a different orientation from heads and shulker boxes
// checked against Deepslate SpecialRenderer and the 1.21 chest atlas layout
impl Frame {
    fn chest_part(
        self,
        faces: &mut Vec<Template>,
        paint: Paint,
        lo: [f32; 3],
        hi: [f32; 3],
        [row, bottom]: [f32; 2],
    ) {
        let [w, h, d] = (Vec3::from(hi) - Vec3::from(lo)).to_array();
        // the front occupies the last strip, the top is the second horizontal patch
        for (dir, rect) in [
            [d, bottom, -d, -h],
            [w + 2. * d, bottom, -d, -h],
            [d, row, w, d],
            [d + w, row, w, d],
            [d + w, bottom, -w, -h],
            [2. * (d + w), bottom, -w, -h],
        ]
        .into_iter()
        .enumerate()
        {
            self.quad(faces, face(lo.into(), hi.into(), dir), paint.rect(rect));
        }
    }

    pub(super) fn chest(self, baker: &mut Baker<'_>, state: &State) -> Result<()> {
        let base = match state.id().trim_start_matches("waxed_") {
            "ender_chest" => "ender",
            "trapped_chest" => "trapped",
            "copper_chest" => "copper",
            "exposed_copper_chest" => "copper_exposed",
            "weathered_copper_chest" => "copper_weathered",
            "oxidized_copper_chest" => "copper_oxidized",
            _ => "normal",
        };
        // left and right are relative to the direction the chest faces
        let (lo, hi, latch, edge, suffix) = match state.property("type") {
            "left" => (-8., 7., -8., -7., "_left"),
            "right" => (-7., 8., 7., 8., "_right"),
            _ => (-7., 7., -1., 1., ""),
        };
        let tex = baker.paint(&format!("entity/chest/{base}{suffix}"))?;
        let parts = &mut baker.faces;
        self.chest_part(parts, tex, [lo, 0., -7.], [hi, 10., 7.], [19., 43.]);
        // only four rows of the lid are visible above the rim when closed
        self.chest_part(parts, tex, [lo, 10., -7.], [hi, 14., 7.], [0., 19.]);
        self.chest_part(parts, tex, [latch, 7., 7.], [edge, 11., 8.], [0., 5.]);
        Ok(())
    }
}
