# A (aarch64-large-rec-writes-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T16:04:02+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 10.665 | 10.665 | 10.665 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.369 | 6.369 | 6.369 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 10.14 | 10.14 | 10.14 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 10.665 | 10.665 | 10.665 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.317 | 2.317 | 2.317 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.981 | 1.981 | 1.981 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.278 | 2.278 | 2.278 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.317 | 2.317 | 2.317 | 1 |
| programs_by_service (recording) | latency max | ms | 9.764 | 9.764 | 9.764 | 1 |
| programs_by_service (recording) | latency p50 | ms | 2.119 | 2.119 | 2.119 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.981 | 2.981 | 2.981 | 1 |
| programs_by_service (recording) | latency p99 | ms | 4.447 | 4.447 | 4.447 | 1 |
| record_by_id (after stop) | latency max | ms | 452.292 | 452.292 | 452.292 | 1 |
| record_by_id (after stop) | latency p50 | ms | 11.825 | 11.825 | 11.825 | 1 |
| record_by_id (after stop) | latency p95 | ms | 427.11 | 427.11 | 427.11 | 1 |
| record_by_id (after stop) | latency p99 | ms | 452.292 | 452.292 | 452.292 | 1 |
| record_by_id (before recording) | latency max | ms | 339.823 | 339.823 | 339.823 | 1 |
| record_by_id (before recording) | latency p50 | ms | 2.767 | 2.767 | 2.767 | 1 |
| record_by_id (before recording) | latency p95 | ms | 306.493 | 306.493 | 306.493 | 1 |
| record_by_id (before recording) | latency p99 | ms | 339.823 | 339.823 | 339.823 | 1 |
| record_by_id (recording) | latency max | ms | 886.262 | 886.262 | 886.262 | 1 |
| record_by_id (recording) | latency p50 | ms | 2.794 | 2.794 | 2.794 | 1 |
| record_by_id (recording) | latency p95 | ms | 289.03 | 289.03 | 289.03 | 1 |
| record_by_id (recording) | latency p99 | ms | 464.331 | 464.331 | 464.331 | 1 |
| record_delete (recording) | latency max | ms | 579.41 | 579.41 | 579.41 | 1 |
| record_delete (recording) | latency p50 | ms | 15.72 | 15.72 | 15.72 | 1 |
| record_delete (recording) | latency p95 | ms | 482.749 | 482.749 | 482.749 | 1 |
| record_delete (recording) | latency p99 | ms | 579.41 | 579.41 | 579.41 | 1 |
| recording | cgroup_current max | bytes | 842756096 | 842756096 | 842756096 | 1 |
| recording | cgroup_current p50 | bytes | 830021632 | 830021632 | 830021632 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 645599 | 645599 | 645599 | 1 |
| recording | packets p50 | packets | 640893 | 640893 | 640893 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 504.796 | 504.796 | 504.796 | 1 |
| recording | start_delay p50 | ms | 28.909 | 28.909 | 28.909 | 1 |
| recording | start_request max | ms | 662.688 | 662.688 | 662.688 | 1 |
| recording | start_request p50 | ms | 19.983 | 19.983 | 19.983 | 1 |
| recording | stop_delay max | ms | 233.062 | 233.062 | 233.062 | 1 |
| recording | stop_delay p50 | ms | 3.812 | 3.812 | 3.812 | 1 |
| recording | stop_request max | ms | 239.341 | 239.341 | 239.341 | 1 |
| recording | stop_request p50 | ms | 13.479 | 13.479 | 13.479 | 1 |
| recording | truncated_bytes max | bytes | 148 | 148 | 148 | 1 |
| recording | truncated_bytes p50 | bytes | 60 | 60 | 60 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 1004.495 | 1004.495 | 1004.495 | 1 |
| records_list (after stop) | latency p50 | ms | 530.743 | 530.743 | 530.743 | 1 |
| records_list (after stop) | latency p95 | ms | 987.857 | 987.857 | 987.857 | 1 |
| records_list (after stop) | latency p99 | ms | 1004.495 | 1004.495 | 1004.495 | 1 |
| records_list (before recording) | latency max | ms | 640.248 | 640.248 | 640.248 | 1 |
| records_list (before recording) | latency p50 | ms | 501.123 | 501.123 | 501.123 | 1 |
| records_list (before recording) | latency p95 | ms | 604.445 | 604.445 | 604.445 | 1 |
| records_list (before recording) | latency p99 | ms | 640.248 | 640.248 | 640.248 | 1 |
| records_list (recording) | latency max | ms | 1052.672 | 1052.672 | 1052.672 | 1 |
| records_list (recording) | latency p50 | ms | 530.052 | 530.052 | 530.052 | 1 |
| records_list (recording) | latency p95 | ms | 643.665 | 643.665 | 643.665 | 1 |
| records_list (recording) | latency p99 | ms | 674.797 | 674.797 | 674.797 | 1 |
| schedule_add (after stop) | latency max | ms | 856.061 | 856.061 | 856.061 | 1 |
| schedule_add (after stop) | latency p50 | ms | 341.682 | 341.682 | 341.682 | 1 |
| schedule_add (after stop) | latency p95 | ms | 854.375 | 854.375 | 854.375 | 1 |
| schedule_add (after stop) | latency p99 | ms | 856.061 | 856.061 | 856.061 | 1 |
| schedule_add (before recording) | latency max | ms | 642.047 | 642.047 | 642.047 | 1 |
| schedule_add (before recording) | latency p50 | ms | 301.003 | 301.003 | 301.003 | 1 |
| schedule_add (before recording) | latency p95 | ms | 377.603 | 377.603 | 377.603 | 1 |
| schedule_add (before recording) | latency p99 | ms | 642.047 | 642.047 | 642.047 | 1 |
| schedule_add (recording) | latency max | ms | 964.068 | 964.068 | 964.068 | 1 |
| schedule_add (recording) | latency p50 | ms | 320.353 | 320.353 | 320.353 | 1 |
| schedule_add (recording) | latency p95 | ms | 430.989 | 430.989 | 430.989 | 1 |
| schedule_add (recording) | latency p99 | ms | 697.675 | 697.675 | 697.675 | 1 |
| whole_run | cgroup_peak | bytes | 904380416 | 904380416 | 904380416 | 1 |
| whole_run | cpu_ms | ms | 286230 | 286230 | 286230 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 37 | 37 | 37 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 306323456 | 306323456 | 306323456 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
