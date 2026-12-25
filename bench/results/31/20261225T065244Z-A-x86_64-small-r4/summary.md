# A (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:52:44+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15320 | 15320 | 15320 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 171425792 | 171425792 | 171425792 | 1 |
| idle | pss | bytes | 115773440 | 115773440 | 115773440 | 1 |
| idle | rss | bytes | 118206464 | 118206464 | 118206464 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.237 | 0.237 | 0.237 | 1 |
| program_by_id | latency p50 | ms | 0.117 | 0.117 | 0.117 | 1 |
| program_by_id | latency p95 | ms | 0.144 | 0.144 | 0.144 | 1 |
| program_by_id | latency p99 | ms | 0.158 | 0.158 | 0.158 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377243 | 1377243 | 1377243 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 7747.345 | 7747.345 | 7747.345 | 1 |
| programs_all | cpu_ms | ms | 51570 | 51570 | 51570 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 69.095 | 69.095 | 69.095 | 1 |
| programs_all | latency p50 | ms | 50.97 | 50.97 | 50.97 | 1 |
| programs_all | latency p95 | ms | 60.035 | 60.035 | 60.035 | 1 |
| programs_all | latency p99 | ms | 63.23 | 63.23 | 63.23 | 1 |
| programs_all | logical_write_bytes | bytes | 20531861072 | 20531861072 | 20531861072 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.183 | 19.183 | 19.183 | 1 |
| programs_by_service | cpu_ms | ms | 690 | 690 | 690 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.154 | 2.154 | 2.154 | 1 |
| programs_by_service | latency p50 | ms | 0.807 | 0.807 | 0.807 | 1 |
| programs_by_service | latency p95 | ms | 0.969 | 0.969 | 0.969 | 1 |
| programs_by_service | latency p99 | ms | 1.019 | 1.019 | 1.019 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310734442 | 310734442 | 310734442 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1196.076 | 1196.076 | 1196.076 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.342 | 0.342 | 0.342 | 1 |
| record_by_id | latency p50 | ms | 0.235 | 0.235 | 0.235 | 1 |
| record_by_id | latency p95 | ms | 0.275 | 0.275 | 0.275 | 1 |
| record_by_id | latency p99 | ms | 0.296 | 0.296 | 0.296 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485198 | 1485198 | 1485198 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4074.259 | 4074.259 | 4074.259 | 1 |
| records_list | cpu_ms | ms | 4450 | 4450 | 4450 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.134 | 7.134 | 7.134 | 1 |
| records_list | latency p50 | ms | 4.619 | 4.619 | 4.619 | 1 |
| records_list | latency p95 | ms | 5.732 | 5.732 | 5.732 | 1 |
| records_list | latency p99 | ms | 6.504 | 6.504 | 6.504 | 1 |
| records_list | logical_write_bytes | bytes | 129047320 | 129047320 | 129047320 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 210.946 | 210.946 | 210.946 | 1 |
| schedule_add | cpu_ms | ms | 1430 | 1430 | 1430 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 11.326 | 11.326 | 11.326 | 1 |
| schedule_add | latency p50 | ms | 4.952 | 4.952 | 4.952 | 1 |
| schedule_add | latency p95 | ms | 8.032 | 8.032 | 8.032 | 1 |
| schedule_add | latency p99 | ms | 8.992 | 8.992 | 8.992 | 1 |
| schedule_add | logical_write_bytes | bytes | 1008434249 | 1008434249 | 1008434249 | 1 |
| schedule_add | physical_write_bytes | bytes | 1008930816 | 1008930816 | 1008930816 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 208.493 | 208.493 | 208.493 | 1 |
| schedule_delete | cpu_ms | ms | 1430 | 1430 | 1430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.176 | 11.176 | 11.176 | 1 |
| schedule_delete | latency p50 | ms | 4.133 | 4.133 | 4.133 | 1 |
| schedule_delete | latency p95 | ms | 8.012 | 8.012 | 8.012 | 1 |
| schedule_delete | latency p99 | ms | 8.958 | 8.958 | 8.958 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1015175158 | 1015175158 | 1015175158 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1017253888 | 1017253888 | 1017253888 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 225.174 | 225.174 | 225.174 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.383 | 0.383 | 0.383 | 1 |
| schedules_list | latency p50 | ms | 0.146 | 0.146 | 0.146 | 1 |
| schedules_list | latency p95 | ms | 0.22 | 0.22 | 0.22 | 1 |
| schedules_list | latency p99 | ms | 0.257 | 0.257 | 0.257 | 1 |
| schedules_list | logical_write_bytes | bytes | 12662000 | 12662000 | 12662000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6165.571 | 6165.571 | 6165.571 | 1 |
| startup | data_ready max | ms | 1837.109 | 1837.109 | 1837.109 | 1 |
| startup | data_ready p50 | ms | 1231.786 | 1231.786 | 1231.786 | 1 |
| startup | http_ready max | ms | 956.157 | 956.157 | 956.157 | 1 |
| startup | http_ready p50 | ms | 495.581 | 495.581 | 495.581 | 1 |
| whole_run | cgroup_peak | bytes | 258031616 | 258031616 | 258031616 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 66080 | 66080 | 66080 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 199143424 | 199143424 | 199143424 | 1 |
