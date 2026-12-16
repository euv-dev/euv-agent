use super::*;

#[test]
fn safe_clamp_f32_handles_finite_normal_and_inverted_bounds() {
    assert_eq!(AgentSafeSync::clamp_f32(5.0, 0.0, 10.0), 5.0);
    assert_eq!(AgentSafeSync::clamp_f32(-1.0, 0.0, 10.0), 0.0);
    assert_eq!(AgentSafeSync::clamp_f32(11.0, 0.0, 10.0), 10.0);
    assert_eq!(AgentSafeSync::clamp_f32(5.0, 10.0, 0.0), 5.0);
    assert_eq!(AgentSafeSync::clamp_f32(-1.0, 10.0, 0.0), 0.0);
    assert_eq!(AgentSafeSync::clamp_f32(11.0, 10.0, 0.0), 10.0);
}

#[test]
fn safe_clamp_f32_normalizes_non_finite_values() {
    assert_eq!(AgentSafeSync::clamp_f32(f32::NAN, 0.0, 10.0), 0.0);
    assert_eq!(AgentSafeSync::clamp_f32(f32::INFINITY, 0.0, 10.0), 10.0);
    assert_eq!(AgentSafeSync::clamp_f32(f32::NEG_INFINITY, 0.0, 10.0), 0.0);
    assert_eq!(AgentSafeSync::clamp_f32(f32::NAN, 10.0, 0.0), 0.0);
    assert_eq!(AgentSafeSync::clamp_f32(f32::INFINITY, 10.0, 0.0), 10.0);
    assert_eq!(AgentSafeSync::clamp_f32(f32::NEG_INFINITY, 10.0, 0.0), 0.0);
}

#[test]
fn safe_clamp_f32_normalizes_non_finite_bounds() {
    assert_eq!(AgentSafeSync::clamp_f32(5.0, f32::NAN, 10.0), 10.0);
    assert_eq!(AgentSafeSync::clamp_f32(5.0, 0.0, f32::NAN), 0.0);
    assert_eq!(AgentSafeSync::clamp_f32(5.0, f32::NAN, f32::NAN), 0.0);
    assert_eq!(AgentSafeSync::clamp_f32(5.0, f32::INFINITY, 10.0), 10.0);
    assert_eq!(AgentSafeSync::clamp_f32(5.0, 0.0, f32::NEG_INFINITY), 0.0);
    assert_eq!(
        AgentSafeSync::clamp_f32(5.0, f32::NEG_INFINITY, f32::INFINITY),
        0.0
    );
}

#[test]
fn non_blocking_lock_helpers_return_none_after_bounded_contention() {
    let lock: Arc<RwLock<u64>> = Arc::new(RwLock::new(7));
    let holder: RwLockWriteGuard<'_, u64> = lock.try_write().unwrap();
    let worker_lock: Arc<RwLock<u64>> = lock.clone();
    let (tx, rx): (Sender<bool>, Receiver<bool>) = channel();
    let worker: JoinHandle<()> = spawn(move || {
        let read: Option<RwLockReadGuard<'_, u64>> = try_safe_rwlock_read(&worker_lock);
        let write: Option<RwLockWriteGuard<'_, u64>> = try_safe_rwlock_write(&worker_lock);
        assert!(tx.send(read.is_none() && write.is_none()).is_ok());
    });
    let bounded: bool = rx
        .recv_timeout(Duration::from_secs(1))
        .expect("non-blocking lock helpers must return after bounded retries");
    assert!(bounded);
    worker.join().expect("lock helper worker must exit");
    drop(holder);
    let read: RwLockReadGuard<'_, u64> = try_safe_rwlock_read(&lock).unwrap();
    assert_eq!(*read, 7);
    drop(read);
    let mut write: RwLockWriteGuard<'_, u64> = try_safe_rwlock_write(&lock).unwrap();
    *write = 9;
    drop(write);
    assert_eq!(*try_safe_rwlock_read(&lock).unwrap(), 9);
}

#[test]
fn safe_rwlock_and_voice_phrase_cache_never_panic_on_contended_current_thread_tokio_runtime() {
    let lock: Arc<RwLock<u64>> = Arc::new(RwLock::new(1));
    let cache: VoicePhraseAudioCache = VoicePhraseAudioCache::new(8);
    let rt: Runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("build current_thread runtime");

    rt.block_on(async {
        let holder_lock: Arc<RwLock<u64>> = Arc::clone(&lock);
        let entered: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let entered_bg: Arc<AtomicBool> = Arc::clone(&entered);
        let holder: JoinHandle<()> = spawn(move || {
            let mut w: RwLockWriteGuard<'_, u64> = AgentSafeSync::rwlock_write(&holder_lock);
            *w = 42;
            entered_bg.store(true, Ordering::Release);
            sleep(Duration::from_millis(15));
        });
        while !entered.load(Ordering::Acquire) {
            yield_now();
        }
        let read_val: u64 = *AgentSafeSync::rwlock_read(&lock);
        assert_eq!(read_val, 42);
        {
            let mut w: RwLockWriteGuard<'_, u64> = AgentSafeSync::rwlock_write(&lock);
            *w = 99;
        }
        assert_eq!(*AgentSafeSync::rwlock_read(&lock), 99);
        holder.join().expect("join holder thread");

        let cache_bg: VoicePhraseAudioCache = cache.clone();
        let cache_worker: JoinHandle<()> = spawn(move || {
            for idx in 0..8u8 {
                let pcm: CachedPcmAudio = CachedPcmAudio::new(24_000, Arc::new(vec![idx; 64]));
                let _: bool = cache_bg.insert("kokoro-v1", 1.0, &format!("ok {idx}"), pcm);
                sleep(Duration::from_millis(2));
            }
        });
        for idx in 0..8u8 {
            let pcm: CachedPcmAudio = CachedPcmAudio::new(24_000, Arc::new(vec![idx; 64]));
            let _: bool = cache.insert("kokoro-v1", 1.0, &format!("hi {idx}"), pcm);
            let fetched: Option<CachedPcmAudio> = cache.get("kokoro-v1", 1.0, &format!("hi {idx}"));
            assert!(fetched.is_some());
        }
        cache_worker.join().expect("join cache worker");
    });
}
