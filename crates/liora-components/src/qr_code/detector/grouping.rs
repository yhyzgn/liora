use super::{
    DetectorError, detect, identify,
    prepare::{ImageBuffer, PreparedImage},
};

impl<S: ImageBuffer> PreparedImage<S> {
    pub(super) fn find_groupings(
        &mut self,
        caps: Vec<detect::CapStone>,
    ) -> Result<Vec<identify::grid::SkewedGridLocation>, DetectorError>
    where
        S: Clone,
    {
        let mut used = Vec::new();
        let mut groups = Vec::new();
        for idx in 0..caps.len() {
            if used.contains(&idx) {
                continue;
            }
            for pair in identify::match_capstones::find_and_rank_possible_neighbors(&caps, idx) {
                if used.contains(&pair.0) || used.contains(&pair.1) {
                    continue;
                }
                let group = identify::match_capstones::CapStoneGroup(
                    caps[pair.0].clone(),
                    caps[idx].clone(),
                    caps[pair.1].clone(),
                );
                let mut candidate = self.clone();
                if identify::grid::SkewedGridLocation::from_group(&mut candidate, group.clone())?
                    .is_none()
                {
                    continue;
                }
                groups.push(group);
                used.extend([pair.0, idx, pair.1]);
                break;
            }
        }
        let mut locations = Vec::with_capacity(groups.len());
        for group in groups {
            if let Some(location) = identify::grid::SkewedGridLocation::from_group(self, group)? {
                locations.push(location);
            }
        }
        Ok(locations)
    }
}
