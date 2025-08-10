export interface ComposeTemplate {
  id: string;
  name: string;
  description: string;
  category: 'web' | 'database' | 'monitoring' | 'development' | 'messaging' | 'storage';
  icon: string;
  yaml: string;
  tags: string[];
}

export const composeTemplates: ComposeTemplate[] = [
  {
    id: 'wordpress-mysql',
    name: 'WordPress + MySQL',
    description: 'Full WordPress CMS with MySQL database backend. Includes persistent volumes for data and uploads.',
    category: 'web',
    icon: 'Globe',
    tags: ['cms', 'php', 'blog', 'website'],
    yaml: `services:
  wordpress:
    image: wordpress:latest
    restart: unless-stopped
    ports:
      - "8080:80"
    environment:
      WORDPRESS_DB_HOST: db
      WORDPRESS_DB_USER: wordpress
      WORDPRESS_DB_PASSWORD: wordpress_password
      WORDPRESS_DB_NAME: wordpress
    volumes:
      - wordpress_data:/var/www/html
    depends_on:
      - db

  db:
    image: mysql:8.0
    restart: unless-stopped
    environment:
      MYSQL_DATABASE: wordpress
      MYSQL_USER: wordpress
      MYSQL_PASSWORD: wordpress_password
      MYSQL_ROOT_PASSWORD: root_password
    volumes:
      - db_data:/var/lib/mysql

volumes:
  wordpress_data:
  db_data:`,
  },
  {
    id: 'nginx-proxy',
    name: 'NGINX Reverse Proxy',
    description: 'NGINX configured as a reverse proxy with custom configuration support and SSL-ready setup.',
    category: 'web',
    icon: 'Shield',
    tags: ['proxy', 'reverse-proxy', 'load-balancer', 'ssl'],
    yaml: `services:
  nginx:
    image: nginx:alpine
    restart: unless-stopped
    ports:
      - "80:80"
      - "443:443"
    volumes:
      - ./nginx.conf:/etc/nginx/nginx.conf:ro
      - ./conf.d:/etc/nginx/conf.d:ro
      - ./certs:/etc/nginx/certs:ro
      - nginx_logs:/var/log/nginx

volumes:
  nginx_logs:`,
  },
  {
    id: 'redis',
    name: 'Redis',
    description: 'Redis in-memory data store with persistent storage and optional password authentication.',
    category: 'database',
    icon: 'Database',
    tags: ['cache', 'key-value', 'in-memory', 'session'],
    yaml: `services:
  redis:
    image: redis:7-alpine
    restart: unless-stopped
    ports:
      - "6379:6379"
    command: redis-server --appendonly yes --requirepass redis_password
    volumes:
      - redis_data:/data

volumes:
  redis_data:`,
  },
  {
    id: 'postgresql',
    name: 'PostgreSQL',
    description: 'PostgreSQL relational database with persistent storage, health checks, and pgAdmin web interface.',
    category: 'database',
    icon: 'Database',
    tags: ['sql', 'relational', 'rdbms', 'postgres'],
    yaml: `services:
  postgres:
    image: postgres:16-alpine
    restart: unless-stopped
    ports:
      - "5432:5432"
    environment:
      POSTGRES_DB: myapp
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: postgres_password
    volumes:
      - postgres_data:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 10s
      timeout: 5s
      retries: 5

  pgadmin:
    image: dpage/pgadmin4:latest
    restart: unless-stopped
    ports:
      - "5050:80"
    environment:
      PGADMIN_DEFAULT_EMAIL: admin@example.com
      PGADMIN_DEFAULT_PASSWORD: admin_password
    volumes:
      - pgadmin_data:/var/lib/pgadmin
    depends_on:
      - postgres

volumes:
  postgres_data:
  pgadmin_data:`,
  },
  {
    id: 'mongodb',
    name: 'MongoDB',
    description: 'MongoDB NoSQL document database with Mongo Express web-based admin interface.',
    category: 'database',
    icon: 'Database',
    tags: ['nosql', 'document', 'json', 'mongo'],
    yaml: `services:
  mongo:
    image: mongo:7
    restart: unless-stopped
    ports:
      - "27017:27017"
    environment:
      MONGO_INITDB_ROOT_USERNAME: root
      MONGO_INITDB_ROOT_PASSWORD: root_password
    volumes:
      - mongo_data:/data/db

  mongo-express:
    image: mongo-express:latest
    restart: unless-stopped
    ports:
      - "8081:8081"
    environment:
      ME_CONFIG_MONGODB_ADMINUSERNAME: root
      ME_CONFIG_MONGODB_ADMINPASSWORD: root_password
      ME_CONFIG_MONGODB_URL: mongodb://root:root_password@mongo:27017/
      ME_CONFIG_BASICAUTH: "false"
    depends_on:
      - mongo

volumes:
  mongo_data:`,
  },
  {
    id: 'elk-stack',
    name: 'ELK Stack',
    description: 'Elasticsearch, Logstash, and Kibana for centralized logging, search, and visualization.',
    category: 'monitoring',
    icon: 'BarChart3',
    tags: ['logging', 'search', 'analytics', 'elasticsearch', 'kibana'],
    yaml: `services:
  elasticsearch:
    image: docker.elastic.co/elasticsearch/elasticsearch:8.12.0
    restart: unless-stopped
    environment:
      - discovery.type=single-node
      - xpack.security.enabled=false
      - "ES_JAVA_OPTS=-Xms512m -Xmx512m"
    ports:
      - "9200:9200"
      - "9300:9300"
    volumes:
      - es_data:/usr/share/elasticsearch/data

  logstash:
    image: docker.elastic.co/logstash/logstash:8.12.0
    restart: unless-stopped
    ports:
      - "5044:5044"
      - "5000:5000/tcp"
      - "5000:5000/udp"
      - "9600:9600"
    volumes:
      - ./logstash/pipeline:/usr/share/logstash/pipeline:ro
    depends_on:
      - elasticsearch

  kibana:
    image: docker.elastic.co/kibana/kibana:8.12.0
    restart: unless-stopped
    ports:
      - "5601:5601"
    environment:
      ELASTICSEARCH_HOSTS: '["http://elasticsearch:9200"]'
    depends_on:
      - elasticsearch

volumes:
  es_data:`,
  },
  {
    id: 'prometheus-grafana',
    name: 'Prometheus + Grafana',
    description: 'Metrics collection with Prometheus and visualization with Grafana dashboards.',
    category: 'monitoring',
    icon: 'Activity',
    tags: ['metrics', 'monitoring', 'alerting', 'dashboards', 'observability'],
    yaml: `services:
  prometheus:
    image: prom/prometheus:latest
    restart: unless-stopped
    ports:
      - "9090:9090"
    volumes:
      - ./prometheus.yml:/etc/prometheus/prometheus.yml:ro
      - prometheus_data:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'
      - '--storage.tsdb.path=/prometheus'
      - '--storage.tsdb.retention.time=30d'

  grafana:
    image: grafana/grafana:latest
    restart: unless-stopped
    ports:
      - "3000:3000"
    environment:
      GF_SECURITY_ADMIN_USER: admin
      GF_SECURITY_ADMIN_PASSWORD: admin_password
      GF_USERS_ALLOW_SIGN_UP: "false"
    volumes:
      - grafana_data:/var/lib/grafana
    depends_on:
      - prometheus

volumes:
  prometheus_data:
  grafana_data:`,
  },
  {
    id: 'rabbitmq',
    name: 'RabbitMQ',
    description: 'RabbitMQ message broker with the management plugin for web-based administration.',
    category: 'messaging',
    icon: 'Mail',
    tags: ['queue', 'amqp', 'message-broker', 'pub-sub'],
    yaml: `services:
  rabbitmq:
    image: rabbitmq:3-management-alpine
    restart: unless-stopped
    ports:
      - "5672:5672"
      - "15672:15672"
    environment:
      RABBITMQ_DEFAULT_USER: admin
      RABBITMQ_DEFAULT_PASS: admin_password
    volumes:
      - rabbitmq_data:/var/lib/rabbitmq

volumes:
  rabbitmq_data:`,
  },
  {
    id: 'minio',
    name: 'MinIO',
    description: 'MinIO S3-compatible object storage server with web console for bucket management.',
    category: 'storage',
    icon: 'HardDrive',
    tags: ['s3', 'object-storage', 'blob', 'compatible'],
    yaml: `services:
  minio:
    image: minio/minio:latest
    restart: unless-stopped
    ports:
      - "9000:9000"
      - "9001:9001"
    environment:
      MINIO_ROOT_USER: minioadmin
      MINIO_ROOT_PASSWORD: minioadmin_password
    command: server /data --console-address ":9001"
    volumes:
      - minio_data:/data
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:9000/minio/health/live"]
      interval: 30s
      timeout: 20s
      retries: 3

volumes:
  minio_data:`,
  },
  {
    id: 'gitea',
    name: 'Gitea',
    description: 'Lightweight self-hosted Git service with PostgreSQL backend. Includes web UI and SSH access.',
    category: 'development',
    icon: 'GitBranch',
    tags: ['git', 'source-control', 'repository', 'self-hosted'],
    yaml: `services:
  gitea:
    image: gitea/gitea:latest
    restart: unless-stopped
    ports:
      - "3000:3000"
      - "2222:22"
    environment:
      - USER_UID=1000
      - USER_GID=1000
      - GITEA__database__DB_TYPE=postgres
      - GITEA__database__HOST=db:5432
      - GITEA__database__NAME=gitea
      - GITEA__database__USER=gitea
      - GITEA__database__PASSWD=gitea_password
    volumes:
      - gitea_data:/data
      - /etc/timezone:/etc/timezone:ro
      - /etc/localtime:/etc/localtime:ro
    depends_on:
      - db

  db:
    image: postgres:16-alpine
    restart: unless-stopped
    environment:
      POSTGRES_DB: gitea
      POSTGRES_USER: gitea
      POSTGRES_PASSWORD: gitea_password
    volumes:
      - gitea_db:/var/lib/postgresql/data

volumes:
  gitea_data:
  gitea_db:`,
  },
  {
    id: 'nextcloud',
    name: 'Nextcloud',
    description: 'Self-hosted file sync and share platform with MariaDB database and Redis caching.',
    category: 'storage',
    icon: 'Cloud',
    tags: ['file-sharing', 'sync', 'collaboration', 'self-hosted'],
    yaml: `services:
  nextcloud:
    image: nextcloud:latest
    restart: unless-stopped
    ports:
      - "8080:80"
    environment:
      MYSQL_HOST: db
      MYSQL_DATABASE: nextcloud
      MYSQL_USER: nextcloud
      MYSQL_PASSWORD: nextcloud_password
      REDIS_HOST: redis
      NEXTCLOUD_ADMIN_USER: admin
      NEXTCLOUD_ADMIN_PASSWORD: admin_password
    volumes:
      - nextcloud_data:/var/www/html
    depends_on:
      - db
      - redis

  db:
    image: mariadb:11
    restart: unless-stopped
    environment:
      MYSQL_DATABASE: nextcloud
      MYSQL_USER: nextcloud
      MYSQL_PASSWORD: nextcloud_password
      MYSQL_ROOT_PASSWORD: root_password
    volumes:
      - nextcloud_db:/var/lib/mysql

  redis:
    image: redis:7-alpine
    restart: unless-stopped
    command: redis-server --appendonly yes

volumes:
  nextcloud_data:
  nextcloud_db:`,
  },
  {
    id: 'traefik',
    name: 'Traefik Reverse Proxy',
    description: 'Modern reverse proxy and load balancer with automatic HTTPS, dashboard, and Docker integration.',
    category: 'web',
    icon: 'Network',
    tags: ['proxy', 'reverse-proxy', 'load-balancer', 'https', 'lets-encrypt'],
    yaml: `services:
  traefik:
    image: traefik:v3.0
    restart: unless-stopped
    ports:
      - "80:80"
      - "443:443"
      - "8080:8080"
    command:
      - "--api.dashboard=true"
      - "--api.insecure=true"
      - "--providers.docker=true"
      - "--providers.docker.exposedbydefault=false"
      - "--entrypoints.web.address=:80"
      - "--entrypoints.websecure.address=:443"
      - "--certificatesresolvers.letsencrypt.acme.httpchallenge=true"
      - "--certificatesresolvers.letsencrypt.acme.httpchallenge.entrypoint=web"
      - "--certificatesresolvers.letsencrypt.acme.email=admin@example.com"
      - "--certificatesresolvers.letsencrypt.acme.storage=/letsencrypt/acme.json"
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock:ro
      - traefik_certs:/letsencrypt

volumes:
  traefik_certs:`,
  },
];

export const categoryLabels: Record<string, string> = {
  web: 'Web & Proxy',
  database: 'Database',
  monitoring: 'Monitoring',
  development: 'Development',
  messaging: 'Messaging',
  storage: 'Storage',
};

export const categoryColors: Record<string, string> = {
  web: 'bg-blue-500/10 text-blue-500 border-blue-500/20',
  database: 'bg-green-500/10 text-green-500 border-green-500/20',
  monitoring: 'bg-purple-500/10 text-purple-500 border-purple-500/20',
  development: 'bg-orange-500/10 text-orange-500 border-orange-500/20',
  messaging: 'bg-pink-500/10 text-pink-500 border-pink-500/20',
  storage: 'bg-cyan-500/10 text-cyan-500 border-cyan-500/20',
};
