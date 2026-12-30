# base (x86_64)

- binary: mirakc 4.0.0-dev.0 e654a2c0cca59f910895fbe0d75fdad20c1c5af4
- started at: 2026-12-30T04:42:52+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| recording | cgroup_current max | bytes | 569090048 | 569090048 | 569090048 | 1 |
| recording | cgroup_current p50 | bytes | 331229184 | 331229184 | 331229184 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 32070 | 32070 | 32070 | 1 |
| recording | packets p50 | packets | 31896 | 31896 | 31896 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 42.067 | 42.067 | 42.067 | 1 |
| recording | start_delay p50 | ms | 31.908 | 31.908 | 31.908 | 1 |
| recording | start_request max | ms | 23.493 | 23.493 | 23.493 | 1 |
| recording | start_request p50 | ms | 6.118 | 6.118 | 6.118 | 1 |
| recording | stop_delay max | ms | 0.785 | 0.785 | 0.785 | 1 |
| recording | stop_delay p50 | ms | -6.586 | -6.586 | -6.586 | 1 |
| recording | stop_request max | ms | 2.651 | 2.651 | 2.651 | 1 |
| recording | stop_request p50 | ms | 0.794 | 0.794 | 0.794 | 1 |
| recording | truncated_bytes max | bytes | 172 | 172 | 172 | 1 |
| recording | truncated_bytes p50 | bytes | 96 | 96 | 96 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| whole_run | cgroup_peak | bytes | 592101376 | 592101376 | 592101376 | 1 |
| whole_run | cpu_ms | ms | 5990 | 5990 | 5990 | 1 |
| whole_run | database_file_updates | count | 2 | 2 | 2 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 1 | 1 | 1 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 71700480 | 71700480 | 71700480 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
