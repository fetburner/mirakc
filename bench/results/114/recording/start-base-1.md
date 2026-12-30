# base (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:36:10+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| recording | cgroup_current max | bytes | 571686912 | 571686912 | 571686912 | 1 |
| recording | cgroup_current p50 | bytes | 331882496 | 331882496 | 331882496 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 31896 | 31896 | 31896 | 1 |
| recording | packets p50 | packets | 31722 | 31722 | 31722 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 42.635 | 42.635 | 42.635 | 1 |
| recording | start_delay p50 | ms | 32.328 | 32.328 | 32.328 | 1 |
| recording | start_request max | ms | 15.215 | 15.215 | 15.215 | 1 |
| recording | start_request p50 | ms | 4.748 | 4.748 | 4.748 | 1 |
| recording | stop_delay max | ms | 1.498 | 1.498 | 1.498 | 1 |
| recording | stop_delay p50 | ms | -5.228 | -5.228 | -5.228 | 1 |
| recording | stop_request max | ms | 2.635 | 2.635 | 2.635 | 1 |
| recording | stop_request p50 | ms | 0.8 | 0.8 | 0.8 | 1 |
| recording | truncated_bytes max | bytes | 172 | 172 | 172 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| whole_run | cgroup_peak | bytes | 594964480 | 594964480 | 594964480 | 1 |
| whole_run | cpu_ms | ms | 6280 | 6280 | 6280 | 1 |
| whole_run | database_file_updates | count | 2 | 2 | 2 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 1 | 1 | 1 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 74711040 | 74711040 | 74711040 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
