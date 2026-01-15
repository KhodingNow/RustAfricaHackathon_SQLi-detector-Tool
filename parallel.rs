use crate::detector::{SqlDetector, DetectionResult};
use rayon::prelude.*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use indicatif::ProgressBar;

pub struct ParallelAnalyzer {
    detector: SqlDetector,
    chunk_size: usize,
}


impl ParallelAnalyzer {
    pub fn new(detector: SqlDetector) -> Self {
        Self {
            detector,
            chunk_size: 1000, ///lines per chunk 
        }
    }

/// Parallel processing with Rayon

pub fn analyze_file_parallel(
    &self,
    file_path: &str,
    show_progress: bool,
    
) -> Result<Vec<DetectionResult>, std::io::Error> {
// Read all lines first - for demo

    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    
    let lines: Vec<String> = reader.lines().collect::<Rsult<Vec<_>, _>>()?;
    
    let pb = if show_progress {
        Some(ProgreeBar::new(lines.len() as u64))
    }else{
        None
    }; 

    // Process in paeallel chunks

    let results: Vec<DetectionResult> = lines
        .par_chunks(self.chunk_size)
        .enumerate()
        .flat_map(|(chunk_idx, chunk)| {
            let mut chunk_results = Vec::new();

            for (local_idx, line) in chunk.iter().enumerate() {
            let line_num = chunk_idx * self.chunk_size + local_idx;
            let mut results = self.detector.check_line(line, line_num);
            chunk_results.append(&mut results);
            }

            if let Some(ref pb) = pb {
                pb.inc(chunk.len() as u64);
            }

            chunk_results
        })

           .collect();

       if let Some(pb) = pb {
            pb.finish_and_clear();
       }

       Ok(results)
}

/// Stream processing for huge files

pub fn analyze_file_sreaming(
       &self, 
       file_path: &str,
       
) -> Result<Vec<DetectionResult>, std::io::Error> {

    use std::sync::mpsc;
    use std::thread;

    let (tx, rx) = mpsc::channel();
    let detector = self.detector.clone() //need to implement clone

// Reader thread

thread::spawn(move || {
    let file = File::open(file_path).unwrap();
    let reader = BufReader::new(file);

    for (line_num, line) in reader.lines().enumerate() {
        let line = line.unwrap();
        let results = detector.check_line(&line, line_num);
        if !results.is_empty() {
            tx.send(results).unwrap();
        }
    }
});

    
// Collect results

let mut all_results = Vec::new();
for results in rx {
    all_results.extend(results);
} 

Ok(all_results)


    }
    
}
