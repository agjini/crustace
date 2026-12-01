use std::thread;
use std::thread::JoinHandle;

struct Worker {
    id: usize,
    thread: JoinHandle<()>,
}

pub struct ThreadPool {
    threads: Vec<Worker>,
}

#[derive(Debug)]
pub struct PoolCreationError;

impl ThreadPool {
    /// Create a new ThreadPool.
    ///
    /// The size is the number of threads in the pool.
    ///
    /// # Panics
    ///
    /// The `new` function will panic if the size is zero.
    pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError> {
        if size == 0 {
            Err(PoolCreationError)
        } else {
            let mut threads = Vec::with_capacity(size);

            for id in 0..size {
                threads.push(Worker::new(id));
            }

            Ok(ThreadPool { threads })
        }
    }

    pub fn execute<F>(&self, job: F)
    where
        F: FnOnce() + Send + 'static,
    {
        job()
    }
}

impl Worker {
    fn new(id: usize) -> Self {
        let thread = thread::spawn(|| {});
        Self { id, thread }
    }
}
