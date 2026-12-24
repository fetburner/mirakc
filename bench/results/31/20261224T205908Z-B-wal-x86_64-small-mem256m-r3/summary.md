# B-wal (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:59:08+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2916352 | 2916352 | 2916352 | 1 |
| idle | cgroup_current | bytes | 170668032 | 170668032 | 170668032 | 1 |
| idle | pss | bytes | 115423232 | 115423232 | 115423232 | 1 |
| idle | rss | bytes | 118001664 | 118001664 | 118001664 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.26 | 0.26 | 0.26 | 1 |
| program_by_id | latency p50 | ms | 0.109 | 0.109 | 0.109 | 1 |
| program_by_id | latency p95 | ms | 0.133 | 0.133 | 0.133 | 1 |
| program_by_id | latency p99 | ms | 0.149 | 0.149 | 0.149 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8338.277 | 8338.277 | 8338.277 | 1 |
| programs_all | cpu_ms | ms | 51740 | 51740 | 51740 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 68.609 | 68.609 | 68.609 | 1 |
| programs_all | latency p50 | ms | 50.708 | 50.708 | 50.708 | 1 |
| programs_all | latency p95 | ms | 61.008 | 61.008 | 61.008 | 1 |
| programs_all | latency p99 | ms | 63.114 | 63.114 | 63.114 | 1 |
| programs_all | logical_write_bytes | bytes | 20531869168 | 20531869168 | 20531869168 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.975 | 18.975 | 18.975 | 1 |
| programs_by_service | cpu_ms | ms | 600 | 600 | 600 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.96 | 0.96 | 0.96 | 1 |
| programs_by_service | latency p50 | ms | 0.753 | 0.753 | 0.753 | 1 |
| programs_by_service | latency p95 | ms | 0.853 | 0.853 | 0.853 | 1 |
| programs_by_service | latency p99 | ms | 0.889 | 0.889 | 0.889 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998809 | 310998809 | 310998809 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1293.198 | 1293.198 | 1293.198 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.38 | 0.38 | 0.38 | 1 |
| record_by_id | latency p50 | ms | 0.174 | 0.174 | 0.174 | 1 |
| record_by_id | latency p95 | ms | 0.215 | 0.215 | 0.215 | 1 |
| record_by_id | latency p99 | ms | 0.24 | 0.24 | 0.24 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482931 | 1482931 | 1482931 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5375.533 | 5375.533 | 5375.533 | 1 |
| records_list | cpu_ms | ms | 850 | 850 | 850 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.262 | 1.262 | 1.262 | 1 |
| records_list | latency p50 | ms | 0.999 | 0.999 | 0.999 | 1 |
| records_list | latency p95 | ms | 1.044 | 1.044 | 1.044 | 1 |
| records_list | latency p99 | ms | 1.074 | 1.074 | 1.074 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 982.1 | 982.1 | 982.1 | 1 |
| schedule_add | cpu_ms | ms | 350 | 350 | 350 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.881 | 2.881 | 2.881 | 1 |
| schedule_add | latency p50 | ms | 0.577 | 0.577 | 0.577 | 1 |
| schedule_add | latency p95 | ms | 0.718 | 0.718 | 0.718 | 1 |
| schedule_add | latency p99 | ms | 0.998 | 0.998 | 0.998 | 1 |
| schedule_add | logical_write_bytes | bytes | 46969967 | 46969967 | 46969967 | 1 |
| schedule_add | physical_write_bytes | bytes | 49659904 | 49659904 | 49659904 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1659.658 | 1659.658 | 1659.658 | 1 |
| schedule_delete | cpu_ms | ms | 290 | 290 | 290 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.59 | 2.59 | 2.59 | 1 |
| schedule_delete | latency p50 | ms | 0.477 | 0.477 | 0.477 | 1 |
| schedule_delete | latency p95 | ms | 0.616 | 0.616 | 0.616 | 1 |
| schedule_delete | latency p99 | ms | 0.818 | 0.818 | 0.818 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39826100 | 39826100 | 39826100 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44212224 | 44212224 | 44212224 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1959.936 | 1959.936 | 1959.936 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.411 | 0.411 | 0.411 | 1 |
| schedules_list | latency p50 | ms | 0.131 | 0.131 | 0.131 | 1 |
| schedules_list | latency p95 | ms | 0.163 | 0.163 | 0.163 | 1 |
| schedules_list | latency p99 | ms | 0.194 | 0.194 | 0.194 | 1 |
| schedules_list | logical_write_bytes | bytes | 12265000 | 12265000 | 12265000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6970.383 | 6970.383 | 6970.383 | 1 |
| startup | data_ready max | ms | 457.719 | 457.719 | 457.719 | 1 |
| startup | data_ready p50 | ms | 439.523 | 439.523 | 439.523 | 1 |
| startup | http_ready max | ms | 88.078 | 88.078 | 88.078 | 1 |
| startup | http_ready p50 | ms | 73.951 | 73.951 | 73.951 | 1 |
| whole_run | cgroup_peak | bytes | 259334144 | 259334144 | 259334144 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 60230 | 60230 | 60230 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 201596928 | 201596928 | 201596928 | 1 |
