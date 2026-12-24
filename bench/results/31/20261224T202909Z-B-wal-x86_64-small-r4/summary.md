# B-wal (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:29:09+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2932736 | 2932736 | 2932736 | 1 |
| idle | cgroup_current | bytes | 171294720 | 171294720 | 171294720 | 1 |
| idle | pss | bytes | 115794944 | 115794944 | 115794944 | 1 |
| idle | rss | bytes | 118317056 | 118317056 | 118317056 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.32 | 0.32 | 0.32 | 1 |
| program_by_id | latency p50 | ms | 0.137 | 0.137 | 0.137 | 1 |
| program_by_id | latency p95 | ms | 0.165 | 0.165 | 0.165 | 1 |
| program_by_id | latency p99 | ms | 0.186 | 0.186 | 0.186 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393408 | 1393408 | 1393408 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6644.333 | 6644.333 | 6644.333 | 1 |
| programs_all | cpu_ms | ms | 65240 | 65240 | 65240 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 84.93 | 84.93 | 84.93 | 1 |
| programs_all | latency p50 | ms | 61.463 | 61.463 | 61.463 | 1 |
| programs_all | latency p95 | ms | 76.503 | 76.503 | 76.503 | 1 |
| programs_all | latency p99 | ms | 81.141 | 81.141 | 81.141 | 1 |
| programs_all | logical_write_bytes | bytes | 20531862000 | 20531862000 | 20531862000 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.101 | 15.101 | 15.101 | 1 |
| programs_by_service | cpu_ms | ms | 790 | 790 | 790 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.301 | 3.301 | 3.301 | 1 |
| programs_by_service | latency p50 | ms | 0.946 | 0.946 | 0.946 | 1 |
| programs_by_service | latency p95 | ms | 1.104 | 1.104 | 1.104 | 1 |
| programs_by_service | latency p99 | ms | 1.153 | 1.153 | 1.153 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310853652 | 310853652 | 310853652 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1022.798 | 1022.798 | 1022.798 | 1 |
| record_by_id | cpu_ms | ms | 140 | 140 | 140 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.51 | 0.51 | 0.51 | 1 |
| record_by_id | latency p50 | ms | 0.25 | 0.25 | 0.25 | 1 |
| record_by_id | latency p95 | ms | 0.349 | 0.349 | 0.349 | 1 |
| record_by_id | latency p99 | ms | 0.381 | 0.381 | 0.381 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480466 | 1480466 | 1480466 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3610.875 | 3610.875 | 3610.875 | 1 |
| records_list | cpu_ms | ms | 1030 | 1030 | 1030 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.375 | 1.375 | 1.375 | 1 |
| records_list | latency p50 | ms | 1.189 | 1.189 | 1.189 | 1 |
| records_list | latency p95 | ms | 1.315 | 1.315 | 1.315 | 1 |
| records_list | latency p99 | ms | 1.34 | 1.34 | 1.34 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 821.471 | 821.471 | 821.471 | 1 |
| schedule_add | cpu_ms | ms | 470 | 470 | 470 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.601 | 3.601 | 3.601 | 1 |
| schedule_add | latency p50 | ms | 0.945 | 0.945 | 0.945 | 1 |
| schedule_add | latency p95 | ms | 1.086 | 1.086 | 1.086 | 1 |
| schedule_add | latency p99 | ms | 1.585 | 1.585 | 1.585 | 1 |
| schedule_add | logical_write_bytes | bytes | 46636745 | 46636745 | 46636745 | 1 |
| schedule_add | physical_write_bytes | bytes | 49364992 | 49364992 | 49364992 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1011.67 | 1011.67 | 1011.67 | 1 |
| schedule_delete | cpu_ms | ms | 420 | 420 | 420 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.095 | 3.095 | 3.095 | 1 |
| schedule_delete | latency p50 | ms | 0.829 | 0.829 | 0.829 | 1 |
| schedule_delete | latency p95 | ms | 0.969 | 0.969 | 0.969 | 1 |
| schedule_delete | latency p99 | ms | 1.229 | 1.229 | 1.229 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39835084 | 39835084 | 39835084 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44191744 | 44191744 | 44191744 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1161.508 | 1161.508 | 1161.508 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.466 | 0.466 | 0.466 | 1 |
| schedules_list | latency p50 | ms | 0.165 | 0.165 | 0.165 | 1 |
| schedules_list | latency p95 | ms | 0.191 | 0.191 | 0.191 | 1 |
| schedules_list | latency p99 | ms | 0.269 | 0.269 | 0.269 | 1 |
| schedules_list | logical_write_bytes | bytes | 15745000 | 15745000 | 15745000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5538.59 | 5538.59 | 5538.59 | 1 |
| startup | data_ready max | ms | 555.538 | 555.538 | 555.538 | 1 |
| startup | data_ready p50 | ms | 544.367 | 544.367 | 544.367 | 1 |
| startup | http_ready max | ms | 86.325 | 86.325 | 86.325 | 1 |
| startup | http_ready p50 | ms | 76.82 | 76.82 | 76.82 | 1 |
| whole_run | cgroup_peak | bytes | 262283264 | 262283264 | 262283264 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 75690 | 75690 | 75690 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 204095488 | 204095488 | 204095488 | 1 |
