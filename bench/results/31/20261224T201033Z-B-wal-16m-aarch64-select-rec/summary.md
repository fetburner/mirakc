# B-wal-16m (aarch64-select-rec)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:10:33+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| live_stream | lost_packets max | packets | 0 | 0 | 0 | 1 |
| live_stream | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| programs_by_service (after stop) | latency max | ms | 13.98 | 13.98 | 13.98 | 1 |
| programs_by_service (after stop) | latency p50 | ms | 6.501 | 6.501 | 6.501 | 1 |
| programs_by_service (after stop) | latency p95 | ms | 11.887 | 11.887 | 11.887 | 1 |
| programs_by_service (after stop) | latency p99 | ms | 13.98 | 13.98 | 13.98 | 1 |
| programs_by_service (before recording) | latency max | ms | 3.277 | 3.277 | 3.277 | 1 |
| programs_by_service (before recording) | latency p50 | ms | 1.468 | 1.468 | 1.468 | 1 |
| programs_by_service (before recording) | latency p95 | ms | 2.48 | 2.48 | 2.48 | 1 |
| programs_by_service (before recording) | latency p99 | ms | 3.277 | 3.277 | 3.277 | 1 |
| programs_by_service (recording) | latency max | ms | 74.644 | 74.644 | 74.644 | 1 |
| programs_by_service (recording) | latency p50 | ms | 1.709 | 1.709 | 1.709 | 1 |
| programs_by_service (recording) | latency p95 | ms | 2.644 | 2.644 | 2.644 | 1 |
| programs_by_service (recording) | latency p99 | ms | 3.255 | 3.255 | 3.255 | 1 |
| record_by_id (after stop) | latency max | ms | 444.279 | 444.279 | 444.279 | 1 |
| record_by_id (after stop) | latency p50 | ms | 8.714 | 8.714 | 8.714 | 1 |
| record_by_id (after stop) | latency p95 | ms | 28.187 | 28.187 | 28.187 | 1 |
| record_by_id (after stop) | latency p99 | ms | 444.279 | 444.279 | 444.279 | 1 |
| record_by_id (before recording) | latency max | ms | 89.808 | 89.808 | 89.808 | 1 |
| record_by_id (before recording) | latency p50 | ms | 3.042 | 3.042 | 3.042 | 1 |
| record_by_id (before recording) | latency p95 | ms | 4.952 | 4.952 | 4.952 | 1 |
| record_by_id (before recording) | latency p99 | ms | 89.808 | 89.808 | 89.808 | 1 |
| record_by_id (recording) | latency max | ms | 744.765 | 744.765 | 744.765 | 1 |
| record_by_id (recording) | latency p50 | ms | 3.214 | 3.214 | 3.214 | 1 |
| record_by_id (recording) | latency p95 | ms | 4.695 | 4.695 | 4.695 | 1 |
| record_by_id (recording) | latency p99 | ms | 85.878 | 85.878 | 85.878 | 1 |
| record_delete (recording) | latency max | ms | 193.925 | 193.925 | 193.925 | 1 |
| record_delete (recording) | latency p50 | ms | 11.399 | 11.399 | 11.399 | 1 |
| record_delete (recording) | latency p95 | ms | 130.565 | 130.565 | 130.565 | 1 |
| record_delete (recording) | latency p99 | ms | 193.925 | 193.925 | 193.925 | 1 |
| recording | cgroup_current max | bytes | 835219456 | 835219456 | 835219456 | 1 |
| recording | cgroup_current p50 | bytes | 816046080 | 816046080 | 816046080 | 1 |
| recording | garbage_bytes max | bytes | 0 | 0 | 0 | 1 |
| recording | garbage_bytes p50 | bytes | 0 | 0 | 0 | 1 |
| recording | lost_packets max | packets | 0 | 0 | 0 | 1 |
| recording | lost_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | packets max | packets | 640196 | 640196 | 640196 | 1 |
| recording | packets p50 | packets | 638801.5 | 638801.5 | 638801.5 | 1 |
| recording | repeated_packets max | packets | 0 | 0 | 0 | 1 |
| recording | repeated_packets p50 | packets | 0 | 0 | 0 | 1 |
| recording | start_delay max | ms | 44.866 | 44.866 | 44.866 | 1 |
| recording | start_delay p50 | ms | 26.722 | 26.722 | 26.722 | 1 |
| recording | start_request max | ms | 133.183 | 133.183 | 133.183 | 1 |
| recording | start_request p50 | ms | 5.54 | 5.54 | 5.54 | 1 |
| recording | stop_delay max | ms | 89.412 | 89.412 | 89.412 | 1 |
| recording | stop_delay p50 | ms | -6.161 | -6.161 | -6.161 | 1 |
| recording | stop_request max | ms | 98.377 | 98.377 | 98.377 | 1 |
| recording | stop_request p50 | ms | 1.262 | 1.262 | 1.262 | 1 |
| recording | truncated_bytes max | bytes | 152 | 152 | 152 | 1 |
| recording | truncated_bytes p50 | bytes | 76 | 76 | 76 | 1 |
| recording | tuner_changes max | count | 0 | 0 | 0 | 1 |
| recording | tuner_changes p50 | count | 0 | 0 | 0 | 1 |
| records_list (after stop) | latency max | ms | 390.161 | 390.161 | 390.161 | 1 |
| records_list (after stop) | latency p50 | ms | 115.956 | 115.956 | 115.956 | 1 |
| records_list (after stop) | latency p95 | ms | 146.484 | 146.484 | 146.484 | 1 |
| records_list (after stop) | latency p99 | ms | 390.161 | 390.161 | 390.161 | 1 |
| records_list (before recording) | latency max | ms | 215.127 | 215.127 | 215.127 | 1 |
| records_list (before recording) | latency p50 | ms | 97.57 | 97.57 | 97.57 | 1 |
| records_list (before recording) | latency p95 | ms | 104.089 | 104.089 | 104.089 | 1 |
| records_list (before recording) | latency p99 | ms | 215.127 | 215.127 | 215.127 | 1 |
| records_list (recording) | latency max | ms | 553.883 | 553.883 | 553.883 | 1 |
| records_list (recording) | latency p50 | ms | 97.73 | 97.73 | 97.73 | 1 |
| records_list (recording) | latency p95 | ms | 102.524 | 102.524 | 102.524 | 1 |
| records_list (recording) | latency p99 | ms | 125.917 | 125.917 | 125.917 | 1 |
| schedule_add (after stop) | latency max | ms | 464.478 | 464.478 | 464.478 | 1 |
| schedule_add (after stop) | latency p50 | ms | 6.652 | 6.652 | 6.652 | 1 |
| schedule_add (after stop) | latency p95 | ms | 138.206 | 138.206 | 138.206 | 1 |
| schedule_add (after stop) | latency p99 | ms | 464.478 | 464.478 | 464.478 | 1 |
| schedule_add (before recording) | latency max | ms | 142.785 | 142.785 | 142.785 | 1 |
| schedule_add (before recording) | latency p50 | ms | 15.305 | 15.305 | 15.305 | 1 |
| schedule_add (before recording) | latency p95 | ms | 129.302 | 129.302 | 129.302 | 1 |
| schedule_add (before recording) | latency p99 | ms | 142.785 | 142.785 | 142.785 | 1 |
| schedule_add (recording) | latency max | ms | 717.019 | 717.019 | 717.019 | 1 |
| schedule_add (recording) | latency p50 | ms | 16.144 | 16.144 | 16.144 | 1 |
| schedule_add (recording) | latency p95 | ms | 135.373 | 135.373 | 135.373 | 1 |
| schedule_add (recording) | latency p99 | ms | 141.147 | 141.147 | 141.147 | 1 |
| whole_run | cgroup_peak | bytes | 884809728 | 884809728 | 884809728 | 1 |
| whole_run | cpu_ms | ms | 135240 | 135240 | 135240 | 1 |
| whole_run | database_file_updates | count | 22 | 22 | 22 | 1 |
| whole_run | dropped_chunk_warnings | lines | 0 | 0 | 0 | 1 |
| whole_run | epg_updates | count | 36 | 36 | 36 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 326721536 | 326721536 | 326721536 | 1 |

## Recording integrity

PASS: every recording finished, and no packet is missing or extra.
