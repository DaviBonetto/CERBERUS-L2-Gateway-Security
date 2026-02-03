# CERBERUS Deployment Guide

## Production Deployment

### Prerequisites

- Linux server (Ubuntu 22.04+ recommended)
- Docker 24+ with Compose V2
- 2GB+ RAM
- Redis 7+

### Quick Deploy

```bash
# Clone and deploy
git clone https://github.com/DaviBonetto/CERBERUS-L2-Gateway-Security.git
cd CERBERUS-L2-Gateway-Security

# Edit environment
cp .env.example .env
nano .env  # Change TITAN_SECRET_KEY!

# Deploy with Docker
docker-compose up -d
```

### Kubernetes

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: cerberus-gateway
spec:
  replicas: 3
  selector:
    matchLabels:
      app: cerberus
  template:
    metadata:
      labels:
        app: cerberus
    spec:
      containers:
        - name: gateway
          image: ghcr.io/davibonetto/cerberus:latest
          ports:
            - containerPort: 8080
          env:
            - name: REDIS_URL
              valueFrom:
                secretKeyRef:
                  name: cerberus-secrets
                  key: redis-url
            - name: TITAN_SECRET_KEY
              valueFrom:
                secretKeyRef:
                  name: cerberus-secrets
                  key: api-key
          resources:
            requests:
              memory: "64Mi"
              cpu: "100m"
            limits:
              memory: "256Mi"
              cpu: "500m"
          livenessProbe:
            httpGet:
              path: /health
              port: 8080
            initialDelaySeconds: 5
            periodSeconds: 10
          readinessProbe:
            httpGet:
              path: /health
              port: 8080
            initialDelaySeconds: 3
            periodSeconds: 5
---
apiVersion: v1
kind: Service
metadata:
  name: cerberus-service
spec:
  selector:
    app: cerberus
  ports:
    - port: 80
      targetPort: 8080
  type: LoadBalancer
```

### Environment Variables

| Variable           | Required | Default | Description            |
| ------------------ | -------- | ------- | ---------------------- |
| `PORT`             | No       | 8080    | Server port            |
| `REDIS_URL`        | Yes      | -       | Redis connection URL   |
| `TITAN_SECRET_KEY` | Yes      | -       | API authentication key |
| `RUST_LOG`         | No       | info    | Log level              |

### Redis Configuration

For production, use Redis Cluster or Redis Sentinel:

```bash
# Redis Sentinel URL
REDIS_URL=redis-sentinel://sentinel1:26379,sentinel2:26379,sentinel3:26379/mymaster

# Redis Cluster URL
REDIS_URL=redis-cluster://node1:6379,node2:6379,node3:6379
```

### TLS/HTTPS

Use a reverse proxy like Nginx or Traefik:

```nginx
server {
    listen 443 ssl;
    server_name api.example.com;

    ssl_certificate /etc/letsencrypt/live/api.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/api.example.com/privkey.pem;

    location / {
        proxy_pass http://localhost:8080;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

### Monitoring

CERBERUS logs in structured format for easy parsing:

```bash
# View logs
docker-compose logs -f gateway

# Export to file
docker-compose logs gateway > cerberus.log
```

### Scaling

Horizontal scaling is supported since Redis handles distributed state:

```bash
# Scale to 5 instances
docker-compose up -d --scale gateway=5
```
