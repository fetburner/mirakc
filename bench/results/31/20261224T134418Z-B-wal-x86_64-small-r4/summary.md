# B-wal (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:44:19+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 3006464 | 3006464 | 3006464 | 1 |
| idle | cgroup_current | bytes | 164212736 | 164212736 | 164212736 | 1 |
| idle | pss | bytes | 108935168 | 108935168 | 108935168 | 1 |
| idle | rss | bytes | 111505408 | 111505408 | 111505408 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.23 | 0.23 | 0.23 | 1 |
| program_by_id | latency p50 | ms | 0.11 | 0.11 | 0.11 | 1 |
| program_by_id | latency p95 | ms | 0.136 | 0.136 | 0.136 | 1 |
| program_by_id | latency p99 | ms | 0.144 | 0.144 | 0.144 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8260.074 | 8260.074 | 8260.074 | 1 |
| programs_all | cpu_ms | ms | 54210 | 54210 | 54210 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.694 | 66.694 | 66.694 | 1 |
| programs_all | latency p50 | ms | 53.197 | 53.197 | 53.197 | 1 |
| programs_all | latency p95 | ms | 61.486 | 61.486 | 61.486 | 1 |
| programs_all | latency p99 | ms | 63.895 | 63.895 | 63.895 | 1 |
| programs_all | logical_write_bytes | bytes | 20531870136 | 20531870136 | 20531870136 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.117 | 18.117 | 18.117 | 1 |
| programs_by_service | cpu_ms | ms | 650 | 650 | 650 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.047 | 1.047 | 1.047 | 1 |
| programs_by_service | latency p50 | ms | 0.77 | 0.77 | 0.77 | 1 |
| programs_by_service | latency p95 | ms | 0.884 | 0.884 | 0.884 | 1 |
| programs_by_service | latency p99 | ms | 0.931 | 0.931 | 0.931 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890619 | 310890619 | 310890619 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1266.115 | 1266.115 | 1266.115 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.36 | 0.36 | 0.36 | 1 |
| record_by_id | latency p50 | ms | 0.18 | 0.18 | 0.18 | 1 |
| record_by_id | latency p95 | ms | 0.217 | 0.217 | 0.217 | 1 |
| record_by_id | latency p99 | ms | 0.24 | 0.24 | 0.24 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5182.89 | 5182.89 | 5182.89 | 1 |
| records_list | cpu_ms | ms | 820 | 820 | 820 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.198 | 1.198 | 1.198 | 1 |
| records_list | latency p50 | ms | 0.934 | 0.934 | 0.934 | 1 |
| records_list | latency p95 | ms | 1.013 | 1.013 | 1.013 | 1 |
| records_list | latency p99 | ms | 1.042 | 1.042 | 1.042 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1043.845 | 1043.845 | 1043.845 | 1 |
| schedule_add | cpu_ms | ms | 340 | 340 | 340 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.097 | 2.097 | 2.097 | 1 |
| schedule_add | latency p50 | ms | 0.516 | 0.516 | 0.516 | 1 |
| schedule_add | latency p95 | ms | 0.639 | 0.639 | 0.639 | 1 |
| schedule_add | latency p99 | ms | 0.873 | 0.873 | 0.873 | 1 |
| schedule_add | logical_write_bytes | bytes | 46829840 | 46829840 | 46829840 | 1 |
| schedule_add | physical_write_bytes | bytes | 49500160 | 49500160 | 49500160 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1853.848 | 1853.848 | 1853.848 | 1 |
| schedule_delete | cpu_ms | ms | 320 | 320 | 320 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.991 | 1.991 | 1.991 | 1 |
| schedule_delete | latency p50 | ms | 0.448 | 0.448 | 0.448 | 1 |
| schedule_delete | latency p95 | ms | 0.581 | 0.581 | 0.581 | 1 |
| schedule_delete | latency p99 | ms | 0.834 | 0.834 | 0.834 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39669420 | 39669420 | 39669420 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44052480 | 44052480 | 44052480 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2066.42 | 2066.42 | 2066.42 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.43 | 0.43 | 0.43 | 1 |
| schedules_list | latency p50 | ms | 0.148 | 0.148 | 0.148 | 1 |
| schedules_list | latency p95 | ms | 0.183 | 0.183 | 0.183 | 1 |
| schedules_list | latency p99 | ms | 0.202 | 0.202 | 0.202 | 1 |
| schedules_list | logical_write_bytes | bytes | 15654000 | 15654000 | 15654000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6100.16 | 6100.16 | 6100.16 | 1 |
| startup | data_ready max | ms | 436.635 | 436.635 | 436.635 | 1 |
| startup | data_ready p50 | ms | 421.274 | 421.274 | 421.274 | 1 |
| startup | http_ready max | ms | 68.446 | 68.446 | 68.446 | 1 |
| startup | http_ready p50 | ms | 62.353 | 62.353 | 62.353 | 1 |
| whole_run | cgroup_peak | bytes | 258101248 | 258101248 | 258101248 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 62370 | 62370 | 62370 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 199897088 | 199897088 | 199897088 | 1 |
