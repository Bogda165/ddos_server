# Docker Deployment Guide

This guide explains how to run the DDoS resilience test server using Docker Compose with PostgreSQL, Rust backend, and Nginx reverse proxy.

## Architecture

```
Internet/Client
     ↓
  Nginx (Port 80)
     ↓
  Rust App (Port 8080)
     ↓
  PostgreSQL (Port 5432)
```

## Quick Start

### 1. Build and Start All Services

```bash
docker-compose up --build
```

This command will:
- Build the Rust application Docker image
- Start PostgreSQL database
- Start the Rust backend server
- Start Nginx as a reverse proxy

### 2. Access the Application

The application is now available through Nginx at:

```bash
# Through Nginx (recommended)
curl http://localhost/health
curl http://localhost/simple
curl http://localhost/db/simple
curl http://localhost/db/complex
curl http://localhost/compute?n=500
```

### 3. Stop All Services

```bash
docker-compose down
```

To remove volumes as well (this will delete the database):

```bash
docker-compose down -v
```

## Services

### PostgreSQL (postgres)
- **Image**: postgres:14-alpine
- **Port**: 5432 (exposed to host)
- **Container**: ddos_test_db
- **Credentials**: 
  - User: postgres
  - Password: postgres
  - Database: testdb

### Rust Application (rust_app)
- **Build**: Custom Dockerfile
- **Port**: 8080 (internal only)
- **Container**: ddos_rust_server
- **Depends on**: PostgreSQL

### Nginx (nginx)
- **Image**: nginx:1.25-alpine
- **Port**: 80 (exposed to host)
- **Container**: ddos_nginx_proxy
- **Config**: ./nginx.conf
- **Depends on**: Rust app

## Nginx Configuration Features

The Nginx configuration includes:

### 1. **Rate Limiting**
- General endpoints: 100 requests/second (burst 20-50)
- Compute endpoint: 10 requests/second (burst 5)

### 2. **Caching** (commented out for now, ready to enable)
- `/health`: 10 seconds cache
- `/simple`: 30 seconds cache
- `/db/*`: 1 minute cache
- `/compute`: 5 minutes cache

### 3. **Security Headers**
- X-Frame-Options: SAMEORIGIN
- X-Content-Type-Options: nosniff
- X-XSS-Protection: enabled

### 4. **Performance**
- HTTP keep-alive connections
- Gzip compression
- Connection pooling to backend

### 5. **Monitoring Headers**
- X-Cache-Status: Shows cache hit/miss status
- Detailed access logs with response times

## Useful Commands

### View Logs

```bash
# All services
docker-compose logs -f

# Specific service
docker-compose logs -f rust_app
docker-compose logs -f nginx
docker-compose logs -f postgres
```

### Restart a Service

```bash
docker-compose restart rust_app
docker-compose restart nginx
```

### Rebuild Rust App After Code Changes

```bash
docker-compose up --build rust_app
```

### Access PostgreSQL

```bash
# Using docker exec
docker exec -it ddos_test_db psql -U postgres -d testdb

# Or from host (if psql is installed)
psql -h localhost -U postgres -d testdb
```

### Check Service Status

```bash
docker-compose ps
```

### View Resource Usage

```bash
docker stats
```

## Testing the Setup

### Basic Connectivity Test

```bash
# Test Nginx is working
curl http://localhost/health

# Check cache headers
curl -I http://localhost/simple
```

### Performance Testing

```bash
# Simple load test with Apache Bench (if installed)
ab -n 1000 -c 10 http://localhost/simple

# Or with curl in a loop
for i in {1..100}; do curl -s http://localhost/simple > /dev/null; echo "Request $i completed"; done
```

### Cache Testing

```bash
# First request (cache MISS)
curl -I http://localhost/compute?n=1000

# Second request (should be cache HIT)
curl -I http://localhost/compute?n=1000

# Different parameter (new cache MISS)
curl -I http://localhost/compute?n=2000
```

## Troubleshooting

### Rust App Won't Start

**Issue**: Database connection error

**Solution**:
```bash
# Check if PostgreSQL is healthy
docker-compose ps

# Wait for PostgreSQL to be fully ready
docker-compose logs postgres
```

### Nginx Shows 502 Bad Gateway

**Issue**: Backend not responding

**Solution**:
```bash
# Check if rust_app is running
docker-compose ps rust_app

# Check rust_app logs
docker-compose logs rust_app

# Restart the service
docker-compose restart rust_app
```

### Port Already in Use

**Issue**: Port 80 or 5432 already bound

**Solution**:
```bash
# Check what's using the port
lsof -i :80
lsof -i :5432

# Either stop the conflicting service or change the port in docker-compose.yml
```

### Need to Reset Everything

```bash
# Stop all services and remove volumes
docker-compose down -v

# Remove all images
docker-compose down --rmi all -v

# Start fresh
docker-compose up --build
```

## Production Considerations

For production deployment, consider:

1. **Enable HTTPS** with SSL certificates
2. **Use secrets** instead of environment variables for passwords
3. **Enable Nginx caching** (currently configured but can be tuned)
4. **Adjust rate limits** based on your requirements
5. **Set up proper logging** and log rotation
6. **Configure firewall rules** to restrict direct access to PostgreSQL
7. **Use multi-stage builds** to reduce image size (already implemented)
8. **Set resource limits** in docker-compose.yml
9. **Implement health checks** for all services (partially done)
10. **Use a production database** instead of default credentials

## Next Steps

According to your project specification, you should:

1. **Set up Prometheus** for metrics collection
2. **Configure Grafana** for visualization
3. **Implement load testing tools** for DDoS simulation
4. **Test caching strategies**:
   - Cache hit ratio monitoring
   - Cache poisoning attempts
   - High-cardinality attacks
   - Cache-busting scenarios
5. **Compare with Varnish** as an alternative to Nginx

## File Structure

```
project/
├── docker-compose.yml    # Multi-service orchestration
├── Dockerfile           # Rust app container definition
├── nginx.conf          # Nginx reverse proxy configuration
├── .dockerignore       # Files to exclude from Docker build
└── src/                # Rust source code
```


