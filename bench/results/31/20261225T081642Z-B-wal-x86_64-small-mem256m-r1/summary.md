# B-wal (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:16:42+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2961408 | 2961408 | 2961408 | 1 |
| idle | cgroup_current | bytes | 158306304 | 158306304 | 158306304 | 1 |
| idle | pss | bytes | 102817792 | 102817792 | 102817792 | 1 |
| idle | rss | bytes | 105328640 | 105328640 | 105328640 | 1 |
| program_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.379 | 0.379 | 0.379 | 1 |
| program_by_id | latency p50 | ms | 0.173 | 0.173 | 0.173 | 1 |
| program_by_id | latency p95 | ms | 0.226 | 0.226 | 0.226 | 1 |
| program_by_id | latency p99 | ms | 0.245 | 0.245 | 0.245 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5088.677 | 5088.677 | 5088.677 | 1 |
| programs_all | cpu_ms | ms | 57040 | 57040 | 57040 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 129.185 | 129.185 | 129.185 | 1 |
| programs_all | latency p50 | ms | 53.826 | 53.826 | 53.826 | 1 |
| programs_all | latency p95 | ms | 64.805 | 64.805 | 64.805 | 1 |
| programs_all | latency p99 | ms | 69.142 | 69.142 | 69.142 | 1 |
| programs_all | logical_write_bytes | bytes | 20531820792 | 20531820792 | 20531820792 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.678 | 17.678 | 17.678 | 1 |
| programs_by_service | cpu_ms | ms | 630 | 630 | 630 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 7.621 | 7.621 | 7.621 | 1 |
| programs_by_service | latency p50 | ms | 0.766 | 0.766 | 0.766 | 1 |
| programs_by_service | latency p95 | ms | 0.876 | 0.876 | 0.876 | 1 |
| programs_by_service | latency p99 | ms | 0.933 | 0.933 | 0.933 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1260.309 | 1260.309 | 1260.309 | 1 |
| record_by_id | cpu_ms | ms | 160 | 160 | 160 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.359 | 0.359 | 0.359 | 1 |
| record_by_id | latency p50 | ms | 0.277 | 0.277 | 0.277 | 1 |
| record_by_id | latency p95 | ms | 0.318 | 0.318 | 0.318 | 1 |
| record_by_id | latency p99 | ms | 0.325 | 0.325 | 0.325 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484048 | 1484048 | 1484048 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3379.81 | 3379.81 | 3379.81 | 1 |
| records_list | cpu_ms | ms | 1140 | 1140 | 1140 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.254 | 2.254 | 2.254 | 1 |
| records_list | latency p50 | ms | 1.259 | 1.259 | 1.259 | 1 |
| records_list | latency p95 | ms | 1.318 | 1.318 | 1.318 | 1 |
| records_list | latency p99 | ms | 1.407 | 1.407 | 1.407 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 777.442 | 777.442 | 777.442 | 1 |
| schedule_add | cpu_ms | ms | 360 | 360 | 360 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 335.634 | 335.634 | 335.634 | 1 |
| schedule_add | latency p50 | ms | 0.615 | 0.615 | 0.615 | 1 |
| schedule_add | latency p95 | ms | 1.066 | 1.066 | 1.066 | 1 |
| schedule_add | latency p99 | ms | 2.245 | 2.245 | 2.245 | 1 |
| schedule_add | logical_write_bytes | bytes | 46835252 | 46835252 | 46835252 | 1 |
| schedule_add | physical_write_bytes | bytes | 49397760 | 49397760 | 49397760 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 892.971 | 892.971 | 892.971 | 1 |
| schedule_delete | cpu_ms | ms | 330 | 330 | 330 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 24.614 | 24.614 | 24.614 | 1 |
| schedule_delete | latency p50 | ms | 0.544 | 0.544 | 0.544 | 1 |
| schedule_delete | latency p95 | ms | 1.238 | 1.238 | 1.238 | 1 |
| schedule_delete | latency p99 | ms | 2.857 | 2.857 | 2.857 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39583988 | 39583988 | 39583988 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43905024 | 43905024 | 43905024 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1497.388 | 1497.388 | 1497.388 | 1 |
| schedules_list | cpu_ms | ms | 110 | 110 | 110 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.321 | 0.321 | 0.321 | 1 |
| schedules_list | latency p50 | ms | 0.255 | 0.255 | 0.255 | 1 |
| schedules_list | latency p95 | ms | 0.279 | 0.279 | 0.279 | 1 |
| schedules_list | latency p99 | ms | 0.287 | 0.287 | 0.287 | 1 |
| schedules_list | logical_write_bytes | bytes | 15399000 | 15399000 | 15399000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3850.011 | 3850.011 | 3850.011 | 1 |
| startup | data_ready max | ms | 749.259 | 749.259 | 749.259 | 1 |
| startup | data_ready p50 | ms | 538.02 | 538.02 | 538.02 | 1 |
| startup | http_ready max | ms | 85.426 | 85.426 | 85.426 | 1 |
| startup | http_ready p50 | ms | 63.7 | 63.7 | 63.7 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 66230 | 66230 | 66230 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235089920 | 235089920 | 235089920 | 1 |
