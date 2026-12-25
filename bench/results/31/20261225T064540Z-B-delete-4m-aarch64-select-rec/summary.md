# B-delete-4m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:45:41+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 4.874 | 4.874 | 4.874 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 2.299 | 2.299 | 2.299 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 4.553 | 4.553 | 4.553 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 4.874 | 4.874 | 4.874 | 1 |
| programs_by_service (before recording) | latency max | ms | 2.628 | 2.628 | 2.628 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 0.911 | 0.911 | 0.911 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 1.365 | 1.365 | 1.365 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 2.259 | 2.259 | 2.259 | 1 |
| programs_by_service (recording) | latency max | ms | 6.916 | 6.916 | 6.916 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.088 | 1.088 | 1.088 | 1 |
| programs_by_service (recording) | latency p95 | ms | 1.447 | 1.447 | 1.447 | 1 |
| programs_by_service (recording) | latency p99 | ms | 1.786 | 1.786 | 1.786 | 1 |
| record_by_id (after stop) | latency max | ms | 344.676 | 344.676 | 344.676 | 1 |
| record_by_id (after stop) | latency p50 | ms | 4.943 | 4.943 | 4.943 | 1 |
| record_by_id (after stop) | latency p95 | ms | 7.229 | 7.229 | 7.229 | 1 |
| record_by_id (after stop) | latency p99 | ms | 344.676 | 344.676 | 344.676 | 1 |
| record_by_id (before recording) | latency max | ms | 89.514 | 89.514 | 89.514 | 1 |
| record_by_id (before recording) | latency p50 | ms | 1.749 | 1.749 | 1.749 | 1 |
| record_by_id (before recording) | latency p95 | ms | 3.925 | 3.925 | 3.925 | 1 |
| record_by_id (before recording) | latency p99 | ms | 66.934 | 66.934 | 66.934 | 1 |
| record_by_id (recording) | latency max | ms | 665.543 | 665.543 | 665.543 | 1 |
| record_by_id (recording) | latency p50 | ms | 1.885 | 1.885 | 1.885 | 1 |
| record_by_id (recording) | latency p95 | ms | 3.959 | 3.959 | 3.959 | 1 |
| record_by_id (recording) | latency p99 | ms | 52.195 | 52.195 | 52.195 | 1 |
| record_delete (recording) | latency max | ms | 107.587 | 107.587 | 107.587 | 1 |
| record_delete (recording) | latency p50 | ms | 10.566 | 10.566 | 10.566 | 1 |
| record_delete (recording) | latency p95 | ms | 62.889 | 62.889 | 62.889 | 1 |
| record_delete (recording) | latency p99 | ms | 107.587 | 107.587 | 107.587 | 1 |
| recording | cgroup_current max | bytes | 849932288 | 849932288 | 849932288 | 1 |
| recording | cgroup_current p50 | bytes | 836014080 | 836014080 | 836014080 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640021 | 640021 | 640021 | 1 |
| recording | packets p50 | packets | 639237 | 639237 | 639237 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 64.168 | 64.168 | 64.168 | 1 |
| recording | start_delay p50 | ms | 20.606 | 20.606 | 20.606 | 1 |
| recording | start_request max | ms | 99.247 | 99.247 | 99.247 | 1 |
| recording | start_request p50 | ms | 15.224 | 15.224 | 15.224 | 1 |
| recording | stop_delay max | ms | 33.884 | 33.884 | 33.884 | 1 |
| recording | stop_delay p50 | ms | -6.654 | -6.654 | -6.654 | 1 |
| recording | stop_request max | ms | 45.898 | 45.898 | 45.898 | 1 |
| recording | stop_request p50 | ms | 0.271 | 0.271 | 0.271 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 104 | 104 | 104 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 180.425 | 180.425 | 180.425 | 1 |
| records_list (after stop) | latency p50 | ms | 89.876 | 89.876 | 89.876 | 1 |
| records_list (after stop) | latency p95 | ms | 137.539 | 137.539 | 137.539 | 1 |
| records_list (after stop) | latency p99 | ms | 180.425 | 180.425 | 180.425 | 1 |
| records_list (before recording) | latency max | ms | 146.309 | 146.309 | 146.309 | 1 |
| records_list (before recording) | latency p50 | ms | 83.099 | 83.099 | 83.099 | 1 |
| records_list (before recording) | latency p95 | ms | 87.19 | 87.19 | 87.19 | 1 |
| records_list (before recording) | latency p99 | ms | 145.343 | 145.343 | 145.343 | 1 |
| records_list (recording) | latency max | ms | 268.393 | 268.393 | 268.393 | 1 |
| records_list (recording) | latency p50 | ms | 83.762 | 83.762 | 83.762 | 1 |
| records_list (recording) | latency p95 | ms | 86.812 | 86.812 | 86.812 | 1 |
| records_list (recording) | latency p99 | ms | 140.135 | 140.135 | 140.135 | 1 |
| schedule_add (after stop) | latency max | ms | 98.139 | 98.139 | 98.139 | 1 |
| schedule_add (after stop) | latency p50 | ms | 7.381 | 7.381 | 7.381 | 1 |
| schedule_add (after stop) | latency p95 | ms | 45.063 | 45.063 | 45.063 | 1 |
| schedule_add (after stop) | latency p99 | ms | 98.139 | 98.139 | 98.139 | 1 |
| schedule_add (before recording) | latency max | ms | 99.705 | 99.705 | 99.705 | 1 |
| schedule_add (before recording) | latency p50 | ms | 3.74 | 3.74 | 3.74 | 1 |
| schedule_add (before recording) | latency p95 | ms | 14.624 | 14.624 | 14.624 | 1 |
| schedule_add (before recording) | latency p99 | ms | 75.819 | 75.819 | 75.819 | 1 |
| schedule_add (recording) | latency max | ms | 666.666 | 666.666 | 666.666 | 1 |
| schedule_add (recording) | latency p50 | ms | 3.942 | 3.942 | 3.942 | 1 |
| schedule_add (recording) | latency p95 | ms | 13.206 | 13.206 | 13.206 | 1 |
| schedule_add (recording) | latency p99 | ms | 82.914 | 82.914 | 82.914 | 1 |
| whole_run | cgroup_peak | bytes | 898633728 | 898633728 | 898633728 | 1 |
| whole_run | cpu_ms | ms | 126530 | 126530 | 126530 | 1 |
| whole_run | database_file_updates | count | 1416 | 1416 | 1416 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 348614656 | 348614656 | 348614656 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
