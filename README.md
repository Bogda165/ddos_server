# DDoS Resilience Test Server

A simple Actix-web server designed for testing caching strategies and DDoS resilience as part of the PIB project.

## Features

The server implements four different endpoint types to test various caching scenarios:

### 1. Simple Request (`/simple`)
- No database interaction
- Returns a JSON response with a message and timestamp
- Ideal for testing pure static content caching
- **Example:**
  ```bash
  curl http://127.0.0.1:8080/simple
  ```

### 2. Simple Database Query (`/db/simple`)
- Performs a basic SELECT query
- Fetches first 5 users from the database
- Tests caching of simple database-backed content
- **Example:**
  ```bash
  curl http://127.0.0.1:8080/db/simple
  ```

### 3. Complex Database Query (`/db/complex`)
- Performs multiple database operations:
  - COUNT aggregation
  - Filtering with WHERE clause
  - Ordering and limiting results
- Returns paginated user list with total count
- Tests caching of complex queries
- **Example:**
  ```bash
  curl http://127.0.0.1:8080/db/complex
  ```

### 4. CPU-Intensive Computation (`/compute`)
- Calculates the nth prime number using trial division
- Accepts query parameter `n` (default: 10000)
- Intentionally slow algorithm for CPU load testing
- Tests caching of computational results
- **Example:**
  ```bash
  curl "http://127.0.0.1:8080/compute?n=5000"
  ```

### Health Check (`/` or `/health`)
- Simple health check endpoint
- Returns service status
- **Example:**
  ```bash
  curl http://127.0.0.1:8080/health
  ```

## Setup

### Prerequisites

- Rust (latest stable version)
- PostgreSQL database
- Environment variables configured

### Database Setup

#### Option 1: Using Docker (Recommended)

The easiest way to get PostgreSQL running:

```bash
# Start PostgreSQL in a Docker container
docker-compose up -d

# Check if it's running
docker-compose ps

# Stop when done
docker-compose down
```

#### Option 2: Local PostgreSQL Installation

1. Install and start PostgreSQL:
   ```bash
   # macOS with Homebrew
   brew install postgresql@14
   brew services start postgresql@14
   
   # Ubuntu/Debian
   sudo apt-get install postgresql postgresql-contrib
   sudo systemctl start postgresql
   ```

2. Create a database:
   ```bash
   createdb testdb
   ```

3. Set the database URL:
   ```bash
   export DATABASE_URL="postgres://postgres:postgres@localhost/testdb"
   ```

### Running the Server

1. Build and run:
   ```bash
   cargo run
   ```

2. The server will:
   - Connect to the database
   - Create the `users` table if it doesn't exist
   - Insert 100 sample users if the table is empty
   - Start listening on `http://127.0.0.1:8080`

3. With logging:
   ```bash
   RUST_LOG=info cargo run
   ```

### Testing the Server

#### Manual Testing

Once the server is running, you can test endpoints manually:

```bash
# Health check
curl http://127.0.0.1:8080/health

# Simple request
curl http://127.0.0.1:8080/simple

# Simple database query
curl http://127.0.0.1:8080/db/simple

# Complex database query
curl http://127.0.0.1:8080/db/complex

# CPU-intensive computation
curl "http://127.0.0.1:8080/compute?n=500"
```

#### Automated Testing

Use the provided test script:

```bash
./test_endpoints.sh
```

This script will:
- Test all endpoints
- Display formatted JSON responses
- Measure response times
- Run multiple iterations for performance analysis

## Environment Variables

- `DATABASE_URL`: PostgreSQL connection string (default: `postgres://postgres:postgres@localhost/testdb`)
- `RUST_LOG`: Logging level (default: `info`, options: `debug`, `info`, `warn`, `error`)

## Project Structure

```
project/
├── Cargo.toml              # Dependencies and project metadata
├── src/
│   ├── main.rs            # Main application with all endpoints
│   └── app.rs             # (Legacy, not used in current version)
├── README.md              # This file
└── project_spesification.md  # Project specification
```

## API Endpoints

| Endpoint | Method | Description | Cache-friendly |
|----------|--------|-------------|----------------|
| `/` | GET | Health check | ✅ Yes |
| `/health` | GET | Health check | ✅ Yes |
| `/simple` | GET | Simple JSON response | ✅ Yes (with short TTL) |
| `/db/simple` | GET | Simple DB query | ✅ Yes |
| `/db/complex` | GET | Complex DB query | ✅ Yes |
| `/compute?n=N` | GET | CPU-intensive computation | ✅ Yes (high TTL) |

## Testing Caching

Once you set up a reverse proxy cache (Varnish/Nginx), you can test:

1. **Static content caching**: Use `/simple` endpoint
2. **Database query caching**: Use `/db/simple` and `/db/complex`
3. **Expensive computation caching**: Use `/compute?n=10000`
4. **Cache busting**: Try different query parameters like `/compute?n=1000`, `/compute?n=2000`
5. **High cardinality attacks**: Generate many unique URLs to cause cache misses

## Next Steps

According to the project specification, the next steps are:

1. Deploy a reverse proxy cache (Varnish or Nginx)
2. Set up Prometheus for metrics collection
3. Configure Grafana for visualization
4. Implement load testing tools
5. Test various caching strategies and DDoS scenarios

## License

This is a university project for educational purposes.

# ddos_server
