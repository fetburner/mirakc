# A (aarch64-large-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:07:49+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1614319 | 1614319 | 1614319 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241528832 | 241528832 | 241528832 | 1 |
| idle | pss | bytes | 117505024 | 117505024 | 117505024 | 1 |
| idle | rss | bytes | 119169024 | 119169024 | 119169024 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.251 | 4.251 | 4.251 | 1 |
| program_by_id | latency p50 | ms | 0.294 | 0.294 | 0.294 | 1 |
| program_by_id | latency p95 | ms | 0.331 | 0.331 | 0.331 | 1 |
| program_by_id | latency p99 | ms | 0.35 | 0.35 | 0.35 | 1 |
| program_by_id | logical_write_bytes | bytes | 1390669 | 1390669 | 1390669 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3112.574 | 3112.574 | 3112.574 | 1 |
| programs_all | cpu_ms | ms | 55480 | 55480 | 55480 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 61.723 | 61.723 | 61.723 | 1 |
| programs_all | latency p50 | ms | 53.138 | 53.138 | 53.138 | 1 |
| programs_all | latency p95 | ms | 57.747 | 57.747 | 57.747 | 1 |
| programs_all | latency p99 | ms | 59.938 | 59.938 | 59.938 | 1 |
| programs_all | logical_write_bytes | bytes | 20531733976 | 20531733976 | 20531733976 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.77 | 18.77 | 18.77 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.22 | 1.22 | 1.22 | 1 |
| programs_by_service | latency p50 | ms | 1.038 | 1.038 | 1.038 | 1 |
| programs_by_service | latency p95 | ms | 1.146 | 1.146 | 1.146 | 1 |
| programs_by_service | latency p99 | ms | 1.185 | 1.185 | 1.185 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310920840 | 310920840 | 310920840 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 937.911 | 937.911 | 937.911 | 1 |
| record_by_id | cpu_ms | ms | 260 | 260 | 260 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.803 | 0.803 | 0.803 | 1 |
| record_by_id | latency p50 | ms | 0.453 | 0.453 | 0.453 | 1 |
| record_by_id | latency p95 | ms | 0.693 | 0.693 | 0.693 | 1 |
| record_by_id | latency p99 | ms | 0.75 | 0.75 | 0.75 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473398 | 1473398 | 1473398 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 1908.867 | 1908.867 | 1908.867 | 1 |
| records_list | cpu_ms | ms | 499580 | 499580 | 499580 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1676.319 | 1676.319 | 1676.319 | 1 |
| records_list | latency p50 | ms | 1325.118 | 1325.118 | 1325.118 | 1 |
| records_list | latency p95 | ms | 1469.466 | 1469.466 | 1469.466 | 1 |
| records_list | latency p99 | ms | 1553.245 | 1553.245 | 1553.245 | 1 |
| records_list | logical_write_bytes | bytes | 12853820256 | 12853820256 | 12853820256 | 1 |
| records_list | physical_write_bytes | bytes | 30576640 | 30576640 | 30576640 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.793 | 0.793 | 0.793 | 1 |
| schedule_add | cpu_ms | ms | 4770 | 4770 | 4770 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 29.573 | 29.573 | 29.573 | 1 |
| schedule_add | latency p50 | ms | 11.922 | 11.922 | 11.922 | 1 |
| schedule_add | latency p95 | ms | 15.886 | 15.886 | 15.886 | 1 |
| schedule_add | latency p99 | ms | 16.025 | 16.025 | 16.025 | 1 |
| schedule_add | logical_write_bytes | bytes | 2603473257 | 2603473257 | 2603473257 | 1 |
| schedule_add | physical_write_bytes | bytes | 2603917312 | 2603917312 | 2603917312 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 84.282 | 84.282 | 84.282 | 1 |
| schedule_delete | cpu_ms | ms | 5060 | 5060 | 5060 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 16.934 | 16.934 | 16.934 | 1 |
| schedule_delete | latency p50 | ms | 11.812 | 11.812 | 11.812 | 1 |
| schedule_delete | latency p95 | ms | 15.009 | 15.009 | 15.009 | 1 |
| schedule_delete | latency p99 | ms | 15.978 | 15.978 | 15.978 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2769583993 | 2769583993 | 2769583993 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2771636224 | 2771636224 | 2771636224 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 87.993 | 87.993 | 87.993 | 1 |
| schedules_list | cpu_ms | ms | 3330 | 3330 | 3330 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.24 | 4.24 | 4.24 | 1 |
| schedules_list | latency p50 | ms | 3.7 | 3.7 | 3.7 | 1 |
| schedules_list | latency p95 | ms | 3.85 | 3.85 | 3.85 | 1 |
| schedules_list | latency p99 | ms | 3.973 | 3.973 | 3.973 | 1 |
| schedules_list | logical_write_bytes | bytes | 1295679000 | 1295679000 | 1295679000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 266.974 | 266.974 | 266.974 | 1 |
| startup | data_ready max | ms | 5008.305 | 5008.305 | 5008.305 | 1 |
| startup | data_ready p50 | ms | 4379.832 | 4379.832 | 4379.832 | 1 |
| startup | http_ready max | ms | 527.74 | 527.74 | 527.74 | 1 |
| startup | http_ready p50 | ms | 60.061 | 60.061 | 60.061 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 625840 | 625840 | 625840 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 245518336 | 245518336 | 245518336 | 1 |
