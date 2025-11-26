use linfa::DatasetBase;
use linfa::traits::Transformer;
use linfa_clustering::Dbscan;
use ndarray::Array2;
use polars::prelude::*;
use std::error::Error;
use std::fs::File;

// =======================================================
// MEDIAN (FAST, ROBUST)
// =======================================================
fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }

    let mid = v.len() / 2;
    v.select_nth_unstable_by(mid, |a, b| a.partial_cmp(b).unwrap());
    let m = v[mid];

    if v.len() % 2 == 1 {
        m
    } else {
        let mut left = v[..mid].to_vec();
        left.select_nth_unstable_by(mid - 1, |a, b| a.partial_cmp(b).unwrap());
        (left[mid - 1] + m) * 0.5
    }
}

fn mad(values: &[f64], med: f64) -> f64 {
    let mut abs_dev: Vec<f64> = values.iter().map(|v| (v - med).abs()).collect();
    let m = median(&mut abs_dev);
    (1.4826 * m).max(1e-8)
}

// =======================================================
// ROLLING STANDARD DEVIATION
// =======================================================
fn rolling_std(x: &[f64], k: usize) -> Vec<f64> {
    let n = x.len();
    let mut out = vec![0.0; n];

    if k == 0 || k > n {
        return out;
    }

    let half = k / 2;

    for i in 0..n {
        let a = i.saturating_sub(half);
        let b = (i + half + 1).min(n);

        let win = &x[a..b];
        let mean = win.iter().sum::<f64>() / win.len() as f64;
        let var = win.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / win.len() as f64;

        out[i] = var.sqrt();
    }

    out
}

// =======================================================
// MAIN ADAPTIVE DBSCAN (POLARS VERSION)
// =======================================================
pub fn run_dbscan_point_features(
    path: &str,
    target_column: &str,
    user_roll_k: usize,
) -> Result<Vec<usize>, Box<dyn Error>> {
    // STEP 1 ─────────────── Load CSV using Polars 0.32
    let file = File::open(path)?;
    let df = CsvReader::new(file).has_header(true).finish()?; // ← This is correct for Polars 0.32

    let col = df
        .column(target_column)
        .map_err(|_| format!("Column '{}' not found", target_column))?;

    let x = col.f64()?.into_no_null_iter().collect::<Vec<f64>>();
    let n = x.len();

    if n < 5 {
        return Err("Not enough points".into());
    }

    // STEP 2 ─────────────── Robust scaling
    let mut tmp = x.clone();
    let med = median(&mut tmp);
    let scale = mad(&x, med);

    let x_scaled: Vec<f64> = x.iter().map(|v| (v - med) / scale).collect();

    // STEP 3 ─────────────── Adaptive rolling window
    let mut roll_k = (((user_roll_k as f64) + (n as f64 / 20.0)) / 2.0).round() as usize;

    roll_k = roll_k.clamp(5, 25);

    let mut vol = rolling_std(&x_scaled, roll_k);
    if n > 1 {
        vol[0] = vol[1];
    }

    let mut tmp_vol = vol.clone();
    let vol_med = median(&mut tmp_vol);
    let vol_scale = mad(&vol, vol_med);

    // STEP 4 ─────────────── Build ndarray feature matrix
    let num_features = 2;
    let mut data = Array2::<f64>::zeros((n, num_features));

    for i in 0..n {
        data[[i, 0]] = x_scaled[i]; // value
        data[[i, 1]] = (vol[i] - vol_med) / vol_scale; // volatility
    }

    for mut row in data.outer_iter_mut() {
        row.mapv_inplace(|v| (v * 1e6).round() / 1e6);
    }

    // STEP 5 ─────────────── min_pts
    let min_pts = (2 * num_features).max(3).min(n / 5);

    // STEP 6 ─────────────── eps via k-distance
    let mut knn = Vec::new();

    for i in 0..n {
        let mut dists = Vec::new();

        for j in 0..n {
            if i == j {
                continue;
            }

            let mut sum = 0.0;
            for f in 0..num_features {
                let dx = data[[i, f]] - data[[j, f]];
                sum += dx * dx;
            }

            dists.push(sum.sqrt());
        }

        dists.sort_by(|a, b| a.partial_cmp(b).unwrap());
        knn.push(dists[min_pts - 1]);
    }

    knn.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let idx = ((knn.len() as f64) * 0.90).round() as usize;
    let eps = (knn[idx.min(knn.len() - 1)] * 1.10).clamp(0.1, 5.0);

    // STEP 7 ─────────────── Run DBSCAN
    let ds = DatasetBase::from(data);

    let clustered = Dbscan::params(min_pts).tolerance(eps).transform(ds)?;

    // STEP 8 ─────────────── Collect outliers
    let outliers = clustered
        .targets()
        .iter()
        .enumerate()
        .filter_map(|(i, lab)| if lab.is_none() { Some(i) } else { None })
        .collect::<Vec<_>>();

    Ok(outliers)
}
