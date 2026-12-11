use crate::qr_code::detector::identify::Point;

#[derive(Debug, PartialEq, Clone)]
pub struct Perspective(pub [f64; 8]);

impl Perspective {
    pub fn create(rect: &[Point; 4], w: f64, h: f64) -> Option<Self> {
        let mut c = [0.0; 8];
        let x0 = rect[0].x as f64;
        let y0 = rect[0].y as f64;
        let x1 = rect[1].x as f64;
        let y1 = rect[1].y as f64;
        let x2 = rect[2].x as f64;
        let y2 = rect[2].y as f64;
        let x3 = rect[3].x as f64;
        let y3 = rect[3].y as f64;
        let wden = w * (x2 * y3 - x3 * y2 + (x3 - x2) * y1 + x1 * (y2 - y3));
        let hden = h * (x2 * y3 + x1 * (y2 - y3) - x3 * y2 + (x3 - x2) * y1);

        if wden < f64::EPSILON || hden < f64::EPSILON {
            return None;
        }

        c[0] = (x1 * (x2 * y3 - x3 * y2)
            + x0 * (-x2 * y3 + x3 * y2 + (x2 - x3) * y1)
            + x1 * (x3 - x2) * y0)
            / wden;
        c[1] = -(x0 * (x2 * y3 + x1 * (y2 - y3) - x2 * y1) - x1 * x3 * y2
            + x2 * x3 * y1
            + (x1 * x3 - x2 * x3) * y0)
            / hden;
        c[2] = x0;
        c[3] = (y0 * (x1 * (y3 - y2) - x2 * y3 + x3 * y2)
            + y1 * (x2 * y3 - x3 * y2)
            + x0 * y1 * (y2 - y3))
            / wden;
        c[4] = (x0 * (y1 * y3 - y2 * y3) + x1 * y2 * y3 - x2 * y1 * y3
            + y0 * (x3 * y2 - x1 * y2 + (x2 - x3) * y1))
            / hden;
        c[5] = y0;
        c[6] = (x1 * (y3 - y2) + x0 * (y2 - y3) + (x2 - x3) * y1 + (x3 - x2) * y0) / wden;
        c[7] = (-x2 * y3 + x1 * y3 + x3 * y2 + x0 * (y1 - y2) - x3 * y1 + (x2 - x1) * y0) / hden;

        if c.iter().any(|coefficient| !coefficient.is_finite()) {
            return None;
        }
        Some(Perspective(c))
    }

    pub fn map(&self, u: f64, v: f64) -> Option<Point> {
        let den = self.0[6] * u + self.0[7] * v + 1.0f64;
        if !den.is_finite() || den == 0.0 {
            return None;
        }
        let x = (self.0[0] * u + self.0[1] * v + self.0[2]) / den;
        let y = (self.0[3] * u + self.0[4] * v + self.0[5]) / den;

        let x = x.round();
        let y = y.round();

        if !den.is_finite()
            || den == 0.0
            || !x.is_finite()
            || !y.is_finite()
            || x < i32::MIN as f64
            || x > i32::MAX as f64
            || y < i32::MIN as f64
            || y > i32::MAX as f64
        {
            return None;
        }
        Some(Point {
            x: x as i32,
            y: y as i32,
        })
    }

    pub fn unmap(&self, p: &Point) -> Option<(f64, f64)> {
        let x = p.x as f64;
        let y = p.y as f64;
        let den = -self.0[0] * self.0[7] * y
            + self.0[1] * self.0[6] * y
            + (self.0[3] * self.0[7] - self.0[4] * self.0[6]) * x
            + self.0[0] * self.0[4]
            - self.0[1] * self.0[3];
        let u = -(self.0[1] * (y - self.0[5]) - self.0[2] * self.0[7] * y
            + (self.0[5] * self.0[7] - self.0[4]) * x
            + self.0[2] * self.0[4])
            / den;
        let v = (self.0[0] * (y - self.0[5]) - self.0[2] * self.0[6] * y
            + (self.0[5] * self.0[6] - self.0[3]) * x
            + self.0[2] * self.0[3])
            / den;

        if !den.is_finite() || den == 0.0 || !u.is_finite() || !v.is_finite() {
            return None;
        }
        Some((u, v))
    }
}

pub fn line_intersect(p0: &Point, p1: &Point, q0: &Point, q1: &Point) -> Option<Point> {
    let a = -(i128::from(p1.y) - i128::from(p0.y));
    let b = i128::from(p1.x) - i128::from(p0.x);
    let c = -(i128::from(q1.y) - i128::from(q0.y));
    let d = i128::from(q1.x) - i128::from(q0.x);
    let e = a * i128::from(p1.x) + b * i128::from(p1.y);
    let f = c * i128::from(q1.x) + d * i128::from(q1.y);
    let det = a * d - b * c;
    if det == 0 {
        return None;
    }
    let x = (d * e - b * f) / det;
    let y = (-c * e + a * f) / det;
    Some(Point {
        x: i32::try_from(x).ok()?,
        y: i32::try_from(y).ok()?,
    })
}

#[derive(Debug, Clone)]
pub(crate) struct BresenhamScan {
    x: i64,
    y: i64,
    dom_step: i64,
    non_step: i64,
    i: i64,
    d: i64,
    n: i64,
    a: i64,
    x_dom: bool,
}

impl BresenhamScan {
    pub fn new(from: &Point, to: &Point) -> Self {
        let n = i64::from(to.x) - i64::from(from.x);
        let d = i64::from(to.y) - i64::from(from.y);
        let x = i64::from(from.x);
        let y = i64::from(from.y);

        let (x_dom, n, d) = if n.abs() > d.abs() {
            (true, d, n)
        } else {
            (false, n, d)
        };

        let (n, non_step) = if n < 0 { (-n, -1) } else { (n, 1) };

        let (d, dom_step) = if d < 0 { (-d, -1) } else { (d, 1) };

        BresenhamScan {
            x,
            y,
            dom_step,
            non_step,
            i: 0,
            d,
            n,
            a: n,
            x_dom,
        }
    }
}

impl Iterator for BresenhamScan {
    type Item = Point;

    fn next(&mut self) -> Option<<Self as Iterator>::Item> {
        if self.i > self.d {
            return None;
        }

        let ret = Point {
            x: i32::try_from(self.x).ok()?,
            y: i32::try_from(self.y).ok()?,
        };

        self.a += self.n;
        let (dom, non) = match (self.x_dom, &mut self.x, &mut self.y) {
            (true, x, y) => (x, y),
            (false, x, y) => (y, x),
        };

        *dom += self.dom_step;
        if self.a >= self.d {
            *non += self.non_step;
            self.a -= self.d;
        }
        self.i += 1;
        Some(ret)
    }
}

#[cfg(test)]
mod tests {
    use super::{BresenhamScan, Point, line_intersect};

    #[test]
    fn line_intersection_uses_wide_intermediates_for_full_i32_ranges() {
        let intersection = line_intersect(
            &Point { x: i32::MIN, y: 0 },
            &Point { x: i32::MAX, y: 0 },
            &Point { x: 0, y: i32::MIN },
            &Point { x: 0, y: i32::MAX },
        );
        assert_eq!(intersection, Some(Point { x: 0, y: 0 }));
    }

    #[test]
    fn bresenham_steps_between_extreme_coordinates_without_overflow() {
        let points: Vec<_> = BresenhamScan::new(
            &Point {
                x: i32::MIN,
                y: i32::MIN,
            },
            &Point {
                x: i32::MAX,
                y: i32::MAX,
            },
        )
        .take(2)
        .collect();
        assert_eq!(
            points,
            [
                Point {
                    x: i32::MIN,
                    y: i32::MIN
                },
                Point {
                    x: i32::MIN + 1,
                    y: i32::MIN + 1
                },
            ]
        );
    }
}
