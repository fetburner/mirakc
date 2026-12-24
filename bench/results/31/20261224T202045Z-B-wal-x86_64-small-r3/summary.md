# B-wal (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:20:45+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2949120 | 2949120 | 2949120 | 1 |
| idle | cgroup_current | bytes | 170770432 | 170770432 | 170770432 | 1 |
| idle | pss | bytes | 115558400 | 115558400 | 115558400 | 1 |
| idle | rss | bytes | 118071296 | 118071296 | 118071296 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.216 | 0.216 | 0.216 | 1 |
| program_by_id | latency p50 | ms | 0.109 | 0.109 | 0.109 | 1 |
| program_by_id | latency p95 | ms | 0.133 | 0.133 | 0.133 | 1 |
| program_by_id | latency p99 | ms | 0.143 | 0.143 | 0.143 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8355.095 | 8355.095 | 8355.095 | 1 |
| programs_all | cpu_ms | ms | 52350 | 52350 | 52350 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 72.06 | 72.06 | 72.06 | 1 |
| programs_all | latency p50 | ms | 51.153 | 51.153 | 51.153 | 1 |
| programs_all | latency p95 | ms | 62.504 | 62.504 | 62.504 | 1 |
| programs_all | latency p99 | ms | 65.701 | 65.701 | 65.701 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871904 | 20531871904 | 20531871904 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.732 | 18.732 | 18.732 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.994 | 0.994 | 0.994 | 1 |
| programs_by_service | latency p50 | ms | 0.748 | 0.748 | 0.748 | 1 |
| programs_by_service | latency p95 | ms | 0.846 | 0.846 | 0.846 | 1 |
| programs_by_service | latency p99 | ms | 0.898 | 0.898 | 0.898 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885208 | 310885208 | 310885208 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1294.541 | 1294.541 | 1294.541 | 1 |
| record_by_id | cpu_ms | ms | 140 | 140 | 140 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.422 | 0.422 | 0.422 | 1 |
| record_by_id | latency p50 | ms | 0.201 | 0.201 | 0.201 | 1 |
| record_by_id | latency p95 | ms | 0.242 | 0.242 | 0.242 | 1 |
| record_by_id | latency p99 | ms | 0.259 | 0.259 | 0.259 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4667.411 | 4667.411 | 4667.411 | 1 |
| records_list | cpu_ms | ms | 840 | 840 | 840 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.246 | 1.246 | 1.246 | 1 |
| records_list | latency p50 | ms | 0.933 | 0.933 | 0.933 | 1 |
| records_list | latency p95 | ms | 1.063 | 1.063 | 1.063 | 1 |
| records_list | latency p99 | ms | 1.098 | 1.098 | 1.098 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1032.444 | 1032.444 | 1032.444 | 1 |
| schedule_add | cpu_ms | ms | 350 | 350 | 350 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.245 | 2.245 | 2.245 | 1 |
| schedule_add | latency p50 | ms | 0.555 | 0.555 | 0.555 | 1 |
| schedule_add | latency p95 | ms | 0.675 | 0.675 | 0.675 | 1 |
| schedule_add | latency p99 | ms | 0.835 | 0.835 | 0.835 | 1 |
| schedule_add | logical_write_bytes | bytes | 46797150 | 46797150 | 46797150 | 1 |
| schedule_add | physical_write_bytes | bytes | 49512448 | 49512448 | 49512448 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1735.093 | 1735.093 | 1735.093 | 1 |
| schedule_delete | cpu_ms | ms | 300 | 300 | 300 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.912 | 2.912 | 2.912 | 1 |
| schedule_delete | latency p50 | ms | 0.469 | 0.469 | 0.469 | 1 |
| schedule_delete | latency p95 | ms | 0.613 | 0.613 | 0.613 | 1 |
| schedule_delete | latency p99 | ms | 0.791 | 0.791 | 0.791 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39751756 | 39751756 | 39751756 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44130304 | 44130304 | 44130304 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1982.796 | 1982.796 | 1982.796 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.329 | 0.329 | 0.329 | 1 |
| schedules_list | latency p50 | ms | 0.148 | 0.148 | 0.148 | 1 |
| schedules_list | latency p95 | ms | 0.195 | 0.195 | 0.195 | 1 |
| schedules_list | latency p99 | ms | 0.216 | 0.216 | 0.216 | 1 |
| schedules_list | logical_write_bytes | bytes | 15172000 | 15172000 | 15172000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5964.621 | 5964.621 | 5964.621 | 1 |
| startup | data_ready max | ms | 468.324 | 468.324 | 468.324 | 1 |
| startup | data_ready p50 | ms | 440.864 | 440.864 | 440.864 | 1 |
| startup | http_ready max | ms | 104.667 | 104.667 | 104.667 | 1 |
| startup | http_ready p50 | ms | 78.555 | 78.555 | 78.555 | 1 |
| whole_run | cgroup_peak | bytes | 258035712 | 258035712 | 258035712 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 60740 | 60740 | 60740 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 200118272 | 200118272 | 200118272 | 1 |
