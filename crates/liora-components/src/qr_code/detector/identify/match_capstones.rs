use crate::qr_code::detector::detect::CapStone;

#[derive(Debug, Clone)]
pub(crate) struct CapStoneGroup(
    pub(crate) CapStone,
    pub(crate) CapStone,
    pub(crate) CapStone,
);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Neighbor {
    index: usize,
    distance: f64,
}

pub fn find_and_rank_possible_neighbors(capstones: &[CapStone], idx: usize) -> Vec<(usize, usize)> {
    const VIABILITY_THRESHOLD: f64 = 0.25;

    let (hlist, vlist) = find_possible_neighbors(capstones, idx);
    let mut res = Vec::new();
    struct NeighborSet {
        score: f64,
        h_index: usize,
        v_index: usize,
    }

    for hn in hlist {
        for vn in vlist.iter() {
            let score = {
                if hn.distance < vn.distance {
                    (1.0f64 - hn.distance / vn.distance).abs()
                } else {
                    (1.0f64 - vn.distance / hn.distance).abs()
                }
            };
            if score < VIABILITY_THRESHOLD {
                res.push(NeighborSet {
                    score,
                    h_index: hn.index,
                    v_index: vn.index,
                });
            }
        }
    }

    res.sort_unstable_by(|a, b| {
        let distance = |candidate: &NeighborSet| {
            let h = capstones[idx]
                .c
                .unmap(&capstones[candidate.h_index].center)
                .map(|(_, h)| (h - 3.5).abs())
                .unwrap_or(f64::INFINITY);
            let v = capstones[idx]
                .c
                .unmap(&capstones[candidate.v_index].center)
                .map(|(v, _)| (v - 3.5).abs())
                .unwrap_or(f64::INFINITY);
            h + v
        };
        distance(a)
            .total_cmp(&distance(b))
            .then_with(|| a.score.total_cmp(&b.score))
    });
    res.iter().map(|n| (n.h_index, n.v_index)).collect()
}

fn find_possible_neighbors(capstones: &[CapStone], idx: usize) -> (Vec<Neighbor>, Vec<Neighbor>) {
    let cap = &capstones[idx];
    let mut hlist = Vec::new();
    let mut vlist = Vec::new();

    for (others_idx, cmp_cap) in capstones.iter().enumerate() {
        if others_idx == idx {
            continue;
        }

        let Some((mut u, mut v)) = cap.c.unmap(&cmp_cap.center) else {
            continue;
        };
        u = (u - 3.5f64).abs();
        v = (v - 3.5f64).abs();

        if u < 0.2f64 * v {
            hlist.push(Neighbor {
                index: others_idx,
                distance: v,
            });
        }

        if v < 0.2f64 * u {
            vlist.push(Neighbor {
                index: others_idx,
                distance: u,
            });
        }
    }

    (hlist, vlist)
}
