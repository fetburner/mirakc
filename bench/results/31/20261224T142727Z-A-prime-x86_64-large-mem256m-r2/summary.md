# A-prime (x86_64-large-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T14:27:27+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1605716 | 1605716 | 1605716 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 243191808 | 243191808 | 243191808 | 1 |
| idle | pss | bytes | 142600192 | 142600192 | 142600192 | 1 |
| idle | rss | bytes | 144982016 | 144982016 | 144982016 | 1 |
| program_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 5.954 | 5.954 | 5.954 | 1 |
| program_by_id | latency p50 | ms | 0.309 | 0.309 | 0.309 | 1 |
| program_by_id | latency p95 | ms | 0.349 | 0.349 | 0.349 | 1 |
| program_by_id | latency p99 | ms | 0.396 | 0.396 | 0.396 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393993 | 1393993 | 1393993 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2923.61 | 2923.61 | 2923.61 | 1 |
| programs_all | cpu_ms | ms | 76560 | 76560 | 76560 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 126.847 | 126.847 | 126.847 | 1 |
| programs_all | latency p50 | ms | 69.031 | 69.031 | 69.031 | 1 |
| programs_all | latency p95 | ms | 97.223 | 97.223 | 97.223 | 1 |
| programs_all | latency p99 | ms | 105.01 | 105.01 | 105.01 | 1 |
| programs_all | logical_write_bytes | bytes | 20531855056 | 20531855056 | 20531855056 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 12.968 | 12.968 | 12.968 | 1 |
| programs_by_service | cpu_ms | ms | 930 | 930 | 930 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.598 | 1.598 | 1.598 | 1 |
| programs_by_service | latency p50 | ms | 1.122 | 1.122 | 1.122 | 1 |
| programs_by_service | latency p95 | ms | 1.289 | 1.289 | 1.289 | 1 |
| programs_by_service | latency p99 | ms | 1.435 | 1.435 | 1.435 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311213670 | 311213670 | 311213670 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 865.465 | 865.465 | 865.465 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.381 | 2.381 | 2.381 | 1 |
| record_by_id | latency p50 | ms | 0.48 | 0.48 | 0.48 | 1 |
| record_by_id | latency p95 | ms | 0.581 | 0.581 | 0.581 | 1 |
| record_by_id | latency p99 | ms | 0.828 | 0.828 | 0.828 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474885 | 1474885 | 1474885 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2027.666 | 2027.666 | 2027.666 | 1 |
| records_list | cpu_ms | ms | 500140 | 500140 | 500140 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1850.857 | 1850.857 | 1850.857 | 1 |
| records_list | latency p50 | ms | 1687.965 | 1687.965 | 1687.965 | 1 |
| records_list | latency p95 | ms | 1773.527 | 1773.527 | 1773.527 | 1 |
| records_list | latency p99 | ms | 1812.934 | 1812.934 | 1812.934 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 31059968 | 31059968 | 31059968 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.589 | 0.589 | 0.589 | 1 |
| schedule_add | cpu_ms | ms | 6810 | 6810 | 6810 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 13.632 | 13.632 | 13.632 | 1 |
| schedule_add | latency p50 | ms | 8.097 | 8.097 | 8.097 | 1 |
| schedule_add | latency p95 | ms | 10.955 | 10.955 | 10.955 | 1 |
| schedule_add | latency p99 | ms | 11.939 | 11.939 | 11.939 | 1 |
| schedule_add | logical_write_bytes | bytes | 2577399791 | 2577399791 | 2577399791 | 1 |
| schedule_add | physical_write_bytes | bytes | 2577936384 | 2577936384 | 2577936384 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 119.595 | 119.595 | 119.595 | 1 |
| schedule_delete | cpu_ms | ms | 7740 | 7740 | 7740 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 14.296 | 14.296 | 14.296 | 1 |
| schedule_delete | latency p50 | ms | 8.367 | 8.367 | 8.367 | 1 |
| schedule_delete | latency p95 | ms | 10.786 | 10.786 | 10.786 | 1 |
| schedule_delete | latency p99 | ms | 11.552 | 11.552 | 11.552 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2742939331 | 2742939331 | 2742939331 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2745065472 | 2745065472 | 2745065472 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 117.099 | 117.099 | 117.099 | 1 |
| schedules_list | cpu_ms | ms | 6110 | 6110 | 6110 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 13.407 | 13.407 | 13.407 | 1 |
| schedules_list | latency p50 | ms | 6.639 | 6.639 | 6.639 | 1 |
| schedules_list | latency p95 | ms | 7.697 | 7.697 | 7.697 | 1 |
| schedules_list | latency p99 | ms | 9.929 | 9.929 | 9.929 | 1 |
| schedules_list | logical_write_bytes | bytes | 1286677000 | 1286677000 | 1286677000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 147.862 | 147.862 | 147.862 | 1 |
| startup | data_ready max | ms | 5056.806 | 5056.806 | 5056.806 | 1 |
| startup | data_ready p50 | ms | 4566.26 | 4566.26 | 4566.26 | 1 |
| startup | http_ready max | ms | 83.113 | 83.113 | 83.113 | 1 |
| startup | http_ready p50 | ms | 67.058 | 67.058 | 67.058 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 360 | 360 | 360 | 1 |
| whole_run | cpu_ms | ms | 662720 | 662720 | 662720 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 240627712 | 240627712 | 240627712 | 1 |
