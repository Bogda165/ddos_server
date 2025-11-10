# Project Specification

### Title: Increasing the Resistance of Web Applications Against DDoS Attacks Using Cache
### Author: Bohdan Koval
### AIS-id: 128373

## 1. Introduction and Overview

Distributed Denial of Service (DDoS) attacks are one of the most common attacks on web applications. Attackers flood servers with requests to exhaust system resources, causing slowdowns or complete shutdowns. One of the most effective methods to reduce the impact of such attacks is caching. Caches can serve repeated requests directly from memory or disk, reducing the need to process every request on the application server.

This project focuses on researching how caching can improve the resilience of a web application against DDoS attacks. The goal is to analyze caching performance, identify weaknesses, and evaluate how different caching strategies improve system stability and performance.

The web application will be placed behind a reverse-proxy cache such as Varnish or Nginx. Tools like Prometheus and Grafana will be used for monitoring and collecting metrics. All testing will be done in a controlled environment.

## 2. Areas to Be Analyzed

The research will focus on:

- Caching layers and architectures: Comparison between reverse-proxy caching and CDN-based caching.
- Caching policies: Static, pseudo-static, dynamic content caching.
- System performance: Measuring the load reduction and latency improvement with caching.
- Known vulnerabilities: Attacks like high-cardinality (CPDoS), cache poisoning, and cache-busting and potentially others.
- Monitoring and detection: How cache metrics can help detect early signs of DDoS behavior and deal with it.

## 3. Problems to Be Addressed

The main problems analyzed in this project will include:

1. How effective caching is at reducing the load on the web application during high traffic.
2. Which caching strategies (TTL, microcache, header normalization) provide the best balance between overhead and protection.
3. How cache behavior changes under cache-miss and cache-busting attacks.
4. How to monitor and detect cache-targeted DDoS patterns using metrics like hit ratio and request cardinality.

## 4. Comparison and Evaluation

The project will compare Varnish and Nginx proxy_cache in terms of:

- Performance: Response time, CPU usage, and backend request reduction.
- Functionality: Ease of configuration, purging, and header control.
- Security: Protection from cache poisoning and CPDoS attacks.

## 5. Vulnerabilities and Known Attacks

Caching can improve resilience but also introduces new vulnerabilities:

- High-cardinality (CPDoS): Attackers send many unique URLs to cause cache misses and overload the origin.
- Cache poisoning: Attackers manipulate headers or parameters so that malicious responses are cached.
- Cache-busting: Random query strings reduce the cache hit ratio.

These issues will be reproduced in a safe, local environment to analyze their impact and possible defenses, such as canonicalizing URLs and limiting cache key variations.

## 6. Tools and Experiment Setup

- Backend: Rust (Actix-web/Axum) with Prometheus metrics.
- Reverse Proxy: Varnish or Nginx configured as cache layer.
- Load Testing: Custom tool for generating controlled traffic.
- Monitoring: Prometheus and Grafana for collecting statistics and visualizing performance.
- Database: PostgreSQL or Redis to simulate backend load.

All tests will take place on isolated infrastructure to ensure safety and reproducibility.

## 7. Timetable and Goals

- Week 1–2: Main research, environment setup, and implementation of a web application.
- Week 3–4: Deploy caching layer and configure monitoring.
- Week 5–6: Perform baseline and warm-cache performance tests.
- Week 7–8: Test microcache and high-cardinality scenarios.
- Week 9–10: Compare Varnish and Nginx results; analyze vulnerabilities.
- Week 11–12: Write final report and prepare presentation.

## 8. Expectations
- Reduced Backend Load: The cache will handle most repeated requests, lowering CPU and database usage on the Rust server
- Increased System Resilience: During DDoS-like floods of repeated requests, the cache will protect most of the traffic, preventing service crashes.
- Improved Throughput After Optimization: Layer-by-layer tuning (cache, web server, DB) will increase stability and allow the system to sustain higher request rates.
- Partial Protection Limitation: The system will remain vulnerable to sophisticated cache-bypassing attacks, highlighting the need for layered defenses.

## 9. References (basic sources)

- RFC 7234 – HTTP/1.1 Caching
- Varnish Documentation
- Nginx Reverse Proxy Cache Documentation
- Prometheus & Grafana Documentation
- Research papers on Cache-Based DDoS Attacks (CPDoS, Cache Poisoning)
