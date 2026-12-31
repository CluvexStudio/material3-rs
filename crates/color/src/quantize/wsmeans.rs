use super::java_random::JavaRandom;
use super::pixel_counts::count_pixels;
use crate::convert::{argb_from_lab, lab_from_argb};
use crate::math::Vec3;

const MAX_ITERATIONS: usize = 10;
const MIN_MOVEMENT_DISTANCE: f64 = 3.0;

/// Groups `pixels` around `starting_clusters` and returns the average color and the size of each
/// group.
///
/// This is a weighted k-means algorithm in L\*a\*b\*. There are at most `max_colors` groups, and
/// not more than starting clusters or different colors.
pub fn wsmeans(pixels: &[u32], starting_clusters: &[u32], max_colors: usize) -> Vec<(u32, u32)> {
    let counts = count_pixels(pixels);
    let points: Vec<Vec3> = counts.iter().map(|&(argb, _)| lab_from_argb(argb)).collect();
    let cluster_count = max_colors.min(points.len()).min(starting_clusters.len());
    if cluster_count == 0 {
        return Vec::new();
    }
    let mut clusters: Vec<Vec3> =
        starting_clusters[..cluster_count].iter().map(|&argb| lab_from_argb(argb)).collect();
    let mut random = JavaRandom::new(0x42688);
    let mut assignments: Vec<usize> =
        points.iter().map(|_| random.below(cluster_count as u32) as usize).collect();
    let mut populations = vec![0; cluster_count];

    let mut distances = vec![vec![-1.0; cluster_count]; cluster_count];
    for iteration in 0..MAX_ITERATIONS {
        for i in 0..cluster_count {
            for j in i + 1..cluster_count {
                let distance = squared_distance(clusters[i], clusters[j]);
                distances[i][j] = distance;
                distances[j][i] = distance;
            }
            distances[i].sort_unstable_by_key(|distance| distance.to_bits() as i64);
        }

        let mut moved = false;
        for (&point, assignment) in points.iter().zip(&mut assignments) {
            let previous_distance = squared_distance(point, clusters[*assignment]);
            let mut nearest = (*assignment, previous_distance);
            for (j, (&cluster, &spacing)) in
                clusters.iter().zip(&distances[*assignment]).enumerate()
            {
                if spacing >= 4.0 * previous_distance {
                    break;
                }
                let distance = squared_distance(point, cluster);
                if distance < nearest.1 {
                    nearest = (j, distance);
                }
            }
            if (nearest.1.sqrt() - previous_distance.sqrt()).abs() > MIN_MOVEMENT_DISTANCE {
                moved = true;
                *assignment = nearest.0;
            }
        }
        if !moved && iteration != 0 {
            break;
        }

        let mut sums = vec![[0.0; 3]; cluster_count];
        populations.fill(0);
        for ((&point, &assignment), &(_, count)) in points.iter().zip(&assignments).zip(&counts) {
            populations[assignment] += count;
            for (sum, component) in sums[assignment].iter_mut().zip(point) {
                *sum += component * f64::from(count);
            }
        }
        for ((cluster, sum), &population) in clusters.iter_mut().zip(sums).zip(&populations) {
            *cluster =
                if population == 0 { [0.0; 3] } else { sum.map(|sum| sum / f64::from(population)) };
        }
    }

    let mut result: Vec<(u32, u32)> = Vec::with_capacity(cluster_count);
    for (cluster, population) in clusters.into_iter().zip(populations) {
        let argb = argb_from_lab(cluster);
        if population != 0 && result.iter().all(|&(other, _)| other != argb) {
            result.push((argb, population));
        }
    }
    result
}

fn squared_distance(a: Vec3, b: Vec3) -> f64 {
    let [l, a, b] = std::array::from_fn(|i| a[i] - b[i]);
    l * l + a * a + b * b
}
