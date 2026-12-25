# A (x86_64-small-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:58:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15850 | 15850 | 15850 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168955904 | 168955904 | 168955904 | 1 |
| idle | pss | bytes | 113485824 | 113485824 | 113485824 | 1 |
| idle | rss | bytes | 115916800 | 115916800 | 115916800 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.426 | 0.426 | 0.426 | 1 |
| program_by_id | latency p50 | ms | 0.17 | 0.17 | 0.17 | 1 |
| program_by_id | latency p95 | ms | 0.196 | 0.196 | 0.196 | 1 |
| program_by_id | latency p99 | ms | 0.21 | 0.21 | 0.21 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5362.036 | 5362.036 | 5362.036 | 1 |
| programs_all | cpu_ms | ms | 56290 | 56290 | 56290 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 84.28 | 84.28 | 84.28 | 1 |
| programs_all | latency p50 | ms | 52.628 | 52.628 | 52.628 | 1 |
| programs_all | latency p95 | ms | 63.323 | 63.323 | 63.323 | 1 |
| programs_all | latency p99 | ms | 66.554 | 66.554 | 66.554 | 1 |
| programs_all | logical_write_bytes | bytes | 20531820184 | 20531820184 | 20531820184 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.912 | 17.912 | 17.912 | 1 |
| programs_by_service | cpu_ms | ms | 650 | 650 | 650 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.041 | 1.041 | 1.041 | 1 |
| programs_by_service | latency p50 | ms | 0.792 | 0.792 | 0.792 | 1 |
| programs_by_service | latency p95 | ms | 0.92 | 0.92 | 0.92 | 1 |
| programs_by_service | latency p99 | ms | 0.965 | 0.965 | 0.965 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1230.497 | 1230.497 | 1230.497 | 1 |
| record_by_id | cpu_ms | ms | 160 | 160 | 160 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.326 | 0.326 | 0.326 | 1 |
| record_by_id | latency p50 | ms | 0.263 | 0.263 | 0.263 | 1 |
| record_by_id | latency p95 | ms | 0.304 | 0.304 | 0.304 | 1 |
| record_by_id | latency p99 | ms | 0.313 | 0.313 | 0.313 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3543.83 | 3543.83 | 3543.83 | 1 |
| records_list | cpu_ms | ms | 4540 | 4540 | 4540 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.836 | 5.836 | 5.836 | 1 |
| records_list | latency p50 | ms | 4.542 | 4.542 | 4.542 | 1 |
| records_list | latency p95 | ms | 4.653 | 4.653 | 4.653 | 1 |
| records_list | latency p99 | ms | 4.975 | 4.975 | 4.975 | 1 |
| records_list | logical_write_bytes | bytes | 129047976 | 129047976 | 129047976 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 226.517 | 226.517 | 226.517 | 1 |
| schedule_add | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 10.584 | 10.584 | 10.584 | 1 |
| schedule_add | latency p50 | ms | 2.48 | 2.48 | 2.48 | 1 |
| schedule_add | latency p95 | ms | 9.311 | 9.311 | 9.311 | 1 |
| schedule_add | latency p99 | ms | 9.894 | 9.894 | 9.894 | 1 |
| schedule_add | logical_write_bytes | bytes | 1023072678 | 1023072678 | 1023072678 | 1 |
| schedule_add | physical_write_bytes | bytes | 1023533056 | 1023533056 | 1023533056 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 261.612 | 261.612 | 261.612 | 1 |
| schedule_delete | cpu_ms | ms | 1420 | 1420 | 1420 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 48.199 | 48.199 | 48.199 | 1 |
| schedule_delete | latency p50 | ms | 2.279 | 2.279 | 2.279 | 1 |
| schedule_delete | latency p95 | ms | 9.549 | 9.549 | 9.549 | 1 |
| schedule_delete | latency p99 | ms | 9.883 | 9.883 | 9.883 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1029351217 | 1029351217 | 1029351217 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1031442432 | 1031442432 | 1031442432 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 276.854 | 276.854 | 276.854 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.295 | 0.295 | 0.295 | 1 |
| schedules_list | latency p50 | ms | 0.201 | 0.201 | 0.201 | 1 |
| schedules_list | latency p95 | ms | 0.257 | 0.257 | 0.257 | 1 |
| schedules_list | latency p99 | ms | 0.275 | 0.275 | 0.275 | 1 |
| schedules_list | logical_write_bytes | bytes | 13199000 | 13199000 | 13199000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4501.378 | 4501.378 | 4501.378 | 1 |
| startup | data_ready max | ms | 1004.639 | 1004.639 | 1004.639 | 1 |
| startup | data_ready p50 | ms | 577.828 | 577.828 | 577.828 | 1 |
| startup | http_ready max | ms | 240.657 | 240.657 | 240.657 | 1 |
| startup | http_ready p50 | ms | 60.647 | 60.647 | 60.647 | 1 |
| whole_run | cgroup_peak | bytes | 287129600 | 287129600 | 287129600 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 71090 | 71090 | 71090 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 228564992 | 228564992 | 228564992 | 1 |
