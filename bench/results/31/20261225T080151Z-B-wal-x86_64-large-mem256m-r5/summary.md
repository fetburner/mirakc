# B-wal (x86_64-large-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:01:51+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27361280 | 27361280 | 27361280 | 1 |
| idle | cgroup_current | bytes | 243355648 | 243355648 | 243355648 | 1 |
| idle | pss | bytes | 137445376 | 137445376 | 137445376 | 1 |
| idle | rss | bytes | 139968512 | 139968512 | 139968512 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.29 | 0.29 | 0.29 | 1 |
| program_by_id | latency p50 | ms | 0.14 | 0.14 | 0.14 | 1 |
| program_by_id | latency p95 | ms | 0.174 | 0.174 | 0.174 | 1 |
| program_by_id | latency p99 | ms | 0.196 | 0.196 | 0.196 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383585 | 1383585 | 1383585 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6416.884 | 6416.884 | 6416.884 | 1 |
| programs_all | cpu_ms | ms | 64210 | 64210 | 64210 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 84.855 | 84.855 | 84.855 | 1 |
| programs_all | latency p50 | ms | 61.858 | 61.858 | 61.858 | 1 |
| programs_all | latency p95 | ms | 75.971 | 75.971 | 75.971 | 1 |
| programs_all | latency p99 | ms | 79.778 | 79.778 | 79.778 | 1 |
| programs_all | logical_write_bytes | bytes | 20531866240 | 20531866240 | 20531866240 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.238 | 15.238 | 15.238 | 1 |
| programs_by_service | cpu_ms | ms | 700 | 700 | 700 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.43 | 1.43 | 1.43 | 1 |
| programs_by_service | latency p50 | ms | 0.816 | 0.816 | 0.816 | 1 |
| programs_by_service | latency p95 | ms | 0.964 | 0.964 | 0.964 | 1 |
| programs_by_service | latency p99 | ms | 1.042 | 1.042 | 1.042 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310987313 | 310987313 | 310987313 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1172.918 | 1172.918 | 1172.918 | 1 |
| record_by_id | cpu_ms | ms | 150 | 150 | 150 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.49 | 0.49 | 0.49 | 1 |
| record_by_id | latency p50 | ms | 0.267 | 0.267 | 0.267 | 1 |
| record_by_id | latency p95 | ms | 0.347 | 0.347 | 0.347 | 1 |
| record_by_id | latency p99 | ms | 0.394 | 0.394 | 0.394 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474083 | 1474083 | 1474083 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3436.135 | 3436.135 | 3436.135 | 1 |
| records_list | cpu_ms | ms | 102260 | 102260 | 102260 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 137.722 | 137.722 | 137.722 | 1 |
| records_list | latency p50 | ms | 113.035 | 113.035 | 113.035 | 1 |
| records_list | latency p95 | ms | 118.54 | 118.54 | 118.54 | 1 |
| records_list | latency p99 | ms | 121.244 | 121.244 | 121.244 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 8.837 | 8.837 | 8.837 | 1 |
| schedule_add | cpu_ms | ms | 540 | 540 | 540 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 10.444 | 10.444 | 10.444 | 1 |
| schedule_add | latency p50 | ms | 1.047 | 1.047 | 1.047 | 1 |
| schedule_add | latency p95 | ms | 1.286 | 1.286 | 1.286 | 1 |
| schedule_add | latency p99 | ms | 2.102 | 2.102 | 2.102 | 1 |
| schedule_add | logical_write_bytes | bytes | 52194154 | 52194154 | 52194154 | 1 |
| schedule_add | physical_write_bytes | bytes | 60981248 | 60981248 | 60981248 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 854.2 | 854.2 | 854.2 | 1 |
| schedule_delete | cpu_ms | ms | 490 | 490 | 490 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.954 | 5.954 | 5.954 | 1 |
| schedule_delete | latency p50 | ms | 0.921 | 0.921 | 0.921 | 1 |
| schedule_delete | latency p95 | ms | 1.044 | 1.044 | 1.044 | 1 |
| schedule_delete | latency p99 | ms | 1.313 | 1.313 | 1.313 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40350724 | 40350724 | 40350724 | 1 |
| schedule_delete | physical_write_bytes | bytes | 50950144 | 50950144 | 50950144 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1021.831 | 1021.831 | 1021.831 | 1 |
| schedules_list | cpu_ms | ms | 3160 | 3160 | 3160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.486 | 4.486 | 4.486 | 1 |
| schedules_list | latency p50 | ms | 3.511 | 3.511 | 3.511 | 1 |
| schedules_list | latency p95 | ms | 3.726 | 3.726 | 3.726 | 1 |
| schedules_list | latency p99 | ms | 3.825 | 3.825 | 3.825 | 1 |
| schedules_list | logical_write_bytes | bytes | 1305046000 | 1305046000 | 1305046000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 280.442 | 280.442 | 280.442 | 1 |
| startup | data_ready max | ms | 2426.697 | 2426.697 | 2426.697 | 1 |
| startup | data_ready p50 | ms | 1746.04 | 1746.04 | 1746.04 | 1 |
| startup | http_ready max | ms | 1038.961 | 1038.961 | 1038.961 | 1 |
| startup | http_ready p50 | ms | 136.9 | 136.9 | 136.9 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 189760 | 189760 | 189760 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 252674048 | 252674048 | 252674048 | 1 |
