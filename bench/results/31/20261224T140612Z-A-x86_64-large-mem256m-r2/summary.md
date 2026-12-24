# A (x86_64-large-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:06:12+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1606010 | 1606010 | 1606010 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241328128 | 241328128 | 241328128 | 1 |
| idle | pss | bytes | 121117696 | 121117696 | 121117696 | 1 |
| idle | rss | bytes | 123404288 | 123404288 | 123404288 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 5.206 | 5.206 | 5.206 | 1 |
| program_by_id | latency p50 | ms | 0.269 | 0.269 | 0.269 | 1 |
| program_by_id | latency p95 | ms | 0.33 | 0.33 | 0.33 | 1 |
| program_by_id | latency p99 | ms | 0.342 | 0.342 | 0.342 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389695 | 1389695 | 1389695 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3295.32 | 3295.32 | 3295.32 | 1 |
| programs_all | cpu_ms | ms | 66700 | 66700 | 66700 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 83.772 | 83.772 | 83.772 | 1 |
| programs_all | latency p50 | ms | 65.083 | 65.083 | 65.083 | 1 |
| programs_all | latency p95 | ms | 74.791 | 74.791 | 74.791 | 1 |
| programs_all | latency p99 | ms | 78.402 | 78.402 | 78.402 | 1 |
| programs_all | logical_write_bytes | bytes | 20531850208 | 20531850208 | 20531850208 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.923 | 14.923 | 14.923 | 1 |
| programs_by_service | cpu_ms | ms | 870 | 870 | 870 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 5.271 | 5.271 | 5.271 | 1 |
| programs_by_service | latency p50 | ms | 1.045 | 1.045 | 1.045 | 1 |
| programs_by_service | latency p95 | ms | 1.183 | 1.183 | 1.183 | 1 |
| programs_by_service | latency p99 | ms | 1.318 | 1.318 | 1.318 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311055366 | 311055366 | 311055366 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 923.165 | 923.165 | 923.165 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.669 | 2.669 | 2.669 | 1 |
| record_by_id | latency p50 | ms | 0.504 | 0.504 | 0.504 | 1 |
| record_by_id | latency p95 | ms | 0.588 | 0.588 | 0.588 | 1 |
| record_by_id | latency p99 | ms | 0.862 | 0.862 | 0.862 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474518 | 1474518 | 1474518 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 1912.201 | 1912.201 | 1912.201 | 1 |
| records_list | cpu_ms | ms | 705630 | 705630 | 705630 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2290.354 | 2290.354 | 2290.354 | 1 |
| records_list | latency p50 | ms | 619.213 | 619.213 | 619.213 | 1 |
| records_list | latency p95 | ms | 2030.867 | 2030.867 | 2030.867 | 1 |
| records_list | latency p99 | ms | 2154.173 | 2154.173 | 2154.173 | 1 |
| records_list | logical_write_bytes | bytes | 12853526336 | 12853526336 | 12853526336 | 1 |
| records_list | physical_write_bytes | bytes | 30560256 | 30560256 | 30560256 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1.013 | 1.013 | 1.013 | 1 |
| schedule_add | cpu_ms | ms | 4660 | 4660 | 4660 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 31.397 | 31.397 | 31.397 | 1 |
| schedule_add | latency p50 | ms | 5.729 | 5.729 | 5.729 | 1 |
| schedule_add | latency p95 | ms | 8.366 | 8.366 | 8.366 | 1 |
| schedule_add | latency p99 | ms | 18.663 | 18.663 | 18.663 | 1 |
| schedule_add | logical_write_bytes | bytes | 2585922231 | 2585922231 | 2585922231 | 1 |
| schedule_add | physical_write_bytes | bytes | 2586431488 | 2586431488 | 2586431488 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 162.053 | 162.053 | 162.053 | 1 |
| schedule_delete | cpu_ms | ms | 4740 | 4740 | 4740 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 28.575 | 28.575 | 28.575 | 1 |
| schedule_delete | latency p50 | ms | 5.786 | 5.786 | 5.786 | 1 |
| schedule_delete | latency p95 | ms | 8.161 | 8.161 | 8.161 | 1 |
| schedule_delete | latency p99 | ms | 19.321 | 19.321 | 19.321 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2751485176 | 2751485176 | 2751485176 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2753564672 | 2753564672 | 2753564672 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 168.535 | 168.535 | 168.535 | 1 |
| schedules_list | cpu_ms | ms | 3540 | 3540 | 3540 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.849 | 5.849 | 5.849 | 1 |
| schedules_list | latency p50 | ms | 3.898 | 3.898 | 3.898 | 1 |
| schedules_list | latency p95 | ms | 4.446 | 4.446 | 4.446 | 1 |
| schedules_list | latency p99 | ms | 4.742 | 4.742 | 4.742 | 1 |
| schedules_list | logical_write_bytes | bytes | 1286971000 | 1286971000 | 1286971000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 250.829 | 250.829 | 250.829 | 1 |
| startup | data_ready max | ms | 4664.938 | 4664.938 | 4664.938 | 1 |
| startup | data_ready p50 | ms | 4397.672 | 4397.672 | 4397.672 | 1 |
| startup | http_ready max | ms | 65.688 | 65.688 | 65.688 | 1 |
| startup | http_ready p50 | ms | 63.584 | 63.584 | 63.584 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 861310 | 861310 | 861310 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 244834304 | 244834304 | 244834304 | 1 |
