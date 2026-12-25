# A (x86_64-large-rec-writes-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:43:20+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 137.982 | 137.982 | 137.982 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.089 | 2.089 | 2.089 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.097 | 4.097 | 4.097 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 137.982 | 137.982 | 137.982 | 1 |
| programs_by_service (before recording) | latency max | ms | 1.468 | 1.468 | 1.468 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.12 | 1.12 | 1.12 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.341 | 1.341 | 1.341 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 1.468 | 1.468 | 1.468 | 1 |
| programs_by_service (recording) | latency max | ms | 69.447 | 69.447 | 69.447 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.23 | 1.23 | 1.23 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.581 | 1.581 | 1.581 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.536 | 4.536 | 4.536 | 1 |
| record_by_id (after stop) | latency max | ms | 1115.305 | 1115.305 | 1115.305 | 1 |
| record_by_id (after stop) | latency p50 | ms | 5.211 | 5.211 | 5.211 | 1 |
| record_by_id (after stop) | latency p95 | ms | 255.305 | 255.305 | 255.305 | 1 |
| record_by_id (after stop) | latency p99 | ms | 1115.305 | 1115.305 | 1115.305 | 1 |
| record_by_id (before recording) | latency max | ms | 258.084 | 258.084 | 258.084 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.366 | 1.366 | 1.366 | 1 |
| record_by_id (before recording) | latency p95 | ms | 140.626 | 140.626 | 140.626 | 1 |
| record_by_id (before recording) | latency p99 | ms | 258.084 | 258.084 | 258.084 | 1 |
| record_by_id (recording) | latency max | ms | 327.085 | 327.085 | 327.085 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.442 | 1.442 | 1.442 | 1 |
| record_by_id (recording) | latency p95 | ms | 71.569 | 71.569 | 71.569 | 1 |
| record_by_id (recording) | latency p99 | ms | 270.565 | 270.565 | 270.565 | 1 |
| record_delete (recording) | latency max | ms | 473.816 | 473.816 | 473.816 | 1 |
| record_delete (recording) | latency p50 | ms | 18.139 | 18.139 | 18.139 | 1 |
| record_delete (recording) | latency p95 | ms | 338.713 | 338.713 | 338.713 | 1 |
| record_delete (recording) | latency p99 | ms | 473.816 | 473.816 | 473.816 | 1 |
| recording | cgroup_current max | bytes | 856768512 | 856768512 | 856768512 | 1 |
| recording | cgroup_current p50 | bytes | 854036480 | 854036480 | 854036480 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 646645 | 646645 | 646645 | 1 |
| recording | packets p50 | packets | 641241 | 641241 | 641241 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 299.574 | 299.574 | 299.574 | 1 |
| recording | start_delay p50 | ms | 28.184 | 28.184 | 28.184 | 1 |
| recording | start_request max | ms | 286.12 | 286.12 | 286.12 | 1 |
| recording | start_request p50 | ms | 45.278 | 45.278 | 45.278 | 1 |
| recording | stop_delay max | ms | 535.904 | 535.904 | 535.904 | 1 |
| recording | stop_delay p50 | ms | 1.798 | 1.798 | 1.798 | 1 |
| recording | stop_request max | ms | 539.978 | 539.978 | 539.978 | 1 |
| recording | stop_request p50 | ms | 5.532 | 5.532 | 5.532 | 1 |
| recording | truncated_bytes max | bytes | 184 | 184 | 184 | 1 |
| recording | truncated_bytes p50 | bytes | 136 | 136 | 136 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 686.486 | 686.486 | 686.486 | 1 |
| records_list (after stop) | latency p50 | ms | 392.87 | 392.87 | 392.87 | 1 |
| records_list (after stop) | latency p95 | ms | 663.098 | 663.098 | 663.098 | 1 |
| records_list (after stop) | latency p99 | ms | 686.486 | 686.486 | 686.486 | 1 |
| records_list (before recording) | latency max | ms | 492.369 | 492.369 | 492.369 | 1 |
| records_list (before recording) | latency p50 | ms | 358.988 | 358.988 | 358.988 | 1 |
| records_list (before recording) | latency p95 | ms | 444.581 | 444.581 | 444.581 | 1 |
| records_list (before recording) | latency p99 | ms | 492.369 | 492.369 | 492.369 | 1 |
| records_list (recording) | latency max | ms | 1072.555 | 1072.555 | 1072.555 | 1 |
| records_list (recording) | latency p50 | ms | 365.687 | 365.687 | 365.687 | 1 |
| records_list (recording) | latency p95 | ms | 451.431 | 451.431 | 451.431 | 1 |
| records_list (recording) | latency p99 | ms | 565.253 | 565.253 | 565.253 | 1 |
| schedule_add (after stop) | latency max | ms | 551.343 | 551.343 | 551.343 | 1 |
| schedule_add (after stop) | latency p50 | ms | 181.455 | 181.455 | 181.455 | 1 |
| schedule_add (after stop) | latency p95 | ms | 367.183 | 367.183 | 367.183 | 1 |
| schedule_add (after stop) | latency p99 | ms | 551.343 | 551.343 | 551.343 | 1 |
| schedule_add (before recording) | latency max | ms | 417.057 | 417.057 | 417.057 | 1 |
| schedule_add (before recording) | latency p50 | ms | 116.9 | 116.9 | 116.9 | 1 |
| schedule_add (before recording) | latency p95 | ms | 230.684 | 230.684 | 230.684 | 1 |
| schedule_add (before recording) | latency p99 | ms | 417.057 | 417.057 | 417.057 | 1 |
| schedule_add (recording) | latency max | ms | 1082.524 | 1082.524 | 1082.524 | 1 |
| schedule_add (recording) | latency p50 | ms | 137.63 | 137.63 | 137.63 | 1 |
| schedule_add (recording) | latency p95 | ms | 239.855 | 239.855 | 239.855 | 1 |
| schedule_add (recording) | latency p99 | ms | 549.671 | 549.671 | 549.671 | 1 |
| whole_run | cgroup_peak | bytes | 925130752 | 925130752 | 925130752 | 1 |
| whole_run | cpu_ms | ms | 260260 | 260260 | 260260 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 337375232 | 337375232 | 337375232 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
