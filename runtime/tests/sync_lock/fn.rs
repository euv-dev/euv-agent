use super::*;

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
            let mut w: RwLockWriteGuard<'_, u64> = safe_rwlock_write(&holder_lock);
            *w = 42;
            entered_bg.store(true, Ordering::Release);
            sleep(Duration::from_millis(15));
        });
        while !entered.load(Ordering::Acquire) {
            yield_now();
        }
        let read_val: u64 = *safe_rwlock_read(&lock);
        assert_eq!(read_val, 42);
        {
            let mut w: RwLockWriteGuard<'_, u64> = safe_rwlock_write(&lock);
            *w = 99;
        }
        assert_eq!(*safe_rwlock_read(&lock), 99);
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
