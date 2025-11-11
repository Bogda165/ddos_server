#!/bin/bash

# Test script for DDoS resilience test server endpoints
# Make sure the server is running before executing this script

BASE_URL="http://127.0.0.1:8080"

echo "======================================="
echo "Testing DDoS Resilience Server Endpoints"
echo "======================================="
echo ""

# Test 1: Health check
echo "1. Testing Health Check Endpoint"
echo "   GET $BASE_URL/health"
curl -s "$BASE_URL/health" | jq '.'
echo ""
echo ""

# Test 2: Simple request
echo "2. Testing Simple Request Endpoint"
echo "   GET $BASE_URL/simple"
curl -s "$BASE_URL/simple" | jq '.'
echo ""
echo ""

# Test 3: Simple database query
echo "3. Testing Simple Database Query Endpoint"
echo "   GET $BASE_URL/db/simple"
curl -s "$BASE_URL/db/simple" | jq '.'
echo ""
echo ""

# Test 4: Complex database query
echo "4. Testing Complex Database Query Endpoint"
echo "   GET $BASE_URL/db/complex"
curl -s "$BASE_URL/db/complex" | jq '.'
echo ""
echo ""

# Test 5: CPU-intensive computation (small)
echo "5. Testing Computation Endpoint (n=100)"
echo "   GET $BASE_URL/compute?n=100"
curl -s "$BASE_URL/compute?n=100" | jq '.'
echo ""
echo ""

# Test 6: CPU-intensive computation (medium)
echo "6. Testing Computation Endpoint (n=1000)"
echo "   GET $BASE_URL/compute?n=1000"
curl -s "$BASE_URL/compute?n=1000" | jq '.'
echo ""
echo ""

# Test 7: Measure response times
echo "7. Response Time Measurements"
echo "   Testing each endpoint 5 times..."
echo ""

for endpoint in "health" "simple" "db/simple" "db/complex" "compute?n=500"; do
    echo "   Endpoint: /$endpoint"
    for i in {1..5}; do
        time_ms=$(curl -o /dev/null -s -w '%{time_total}\n' "$BASE_URL/$endpoint")
        echo "      Attempt $i: ${time_ms}s"
    done
    echo ""
done

echo "======================================="
echo "All tests completed!"
echo "======================================="

