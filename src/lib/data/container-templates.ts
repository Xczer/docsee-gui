export interface ContainerTemplate {
  id: string;
  name: string;
  description: string;
  category: string;
  image: string;
  tag: string;
  ports: { hostPort: string; containerPort: string; protocol: string }[];
  env: { key: string; value: string }[];
  volumes: { hostPath: string; containerPath: string }[];
  restartPolicy: string;
  networkMode: string;
}

export const containerTemplates: ContainerTemplate[] = [
  // Web Servers
  {
    id: "nginx",
    name: "Nginx",
    description: "High-performance web server and reverse proxy",
    category: "Web Servers",
    image: "nginx",
    tag: "latest",
    ports: [{ hostPort: "8080", containerPort: "80", protocol: "tcp" }],
    env: [],
    volumes: [],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  {
    id: "apache",
    name: "Apache HTTP Server",
    description: "The Apache HTTP Server Project",
    category: "Web Servers",
    image: "httpd",
    tag: "latest",
    ports: [{ hostPort: "8080", containerPort: "80", protocol: "tcp" }],
    env: [],
    volumes: [],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  // Databases
  {
    id: "postgres",
    name: "PostgreSQL",
    description: "Advanced open-source relational database",
    category: "Databases",
    image: "postgres",
    tag: "16",
    ports: [{ hostPort: "5432", containerPort: "5432", protocol: "tcp" }],
    env: [
      { key: "POSTGRES_PASSWORD", value: "changeme" },
      { key: "POSTGRES_DB", value: "mydb" },
    ],
    volumes: [{ hostPath: "", containerPath: "/var/lib/postgresql/data" }],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  {
    id: "mysql",
    name: "MySQL",
    description: "Popular open-source relational database",
    category: "Databases",
    image: "mysql",
    tag: "8",
    ports: [{ hostPort: "3306", containerPort: "3306", protocol: "tcp" }],
    env: [
      { key: "MYSQL_ROOT_PASSWORD", value: "changeme" },
      { key: "MYSQL_DATABASE", value: "mydb" },
    ],
    volumes: [{ hostPath: "", containerPath: "/var/lib/mysql" }],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  {
    id: "mariadb",
    name: "MariaDB",
    description: "Community-developed fork of MySQL",
    category: "Databases",
    image: "mariadb",
    tag: "11",
    ports: [{ hostPort: "3306", containerPort: "3306", protocol: "tcp" }],
    env: [
      { key: "MARIADB_ROOT_PASSWORD", value: "changeme" },
      { key: "MARIADB_DATABASE", value: "mydb" },
    ],
    volumes: [{ hostPath: "", containerPath: "/var/lib/mysql" }],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  {
    id: "mongodb",
    name: "MongoDB",
    description: "Document-oriented NoSQL database",
    category: "Databases",
    image: "mongo",
    tag: "7",
    ports: [{ hostPort: "27017", containerPort: "27017", protocol: "tcp" }],
    env: [
      { key: "MONGO_INITDB_ROOT_USERNAME", value: "admin" },
      { key: "MONGO_INITDB_ROOT_PASSWORD", value: "changeme" },
    ],
    volumes: [{ hostPath: "", containerPath: "/data/db" }],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  // Caching
  {
    id: "redis",
    name: "Redis",
    description: "In-memory data structure store and cache",
    category: "Caching",
    image: "redis",
    tag: "7",
    ports: [{ hostPort: "6379", containerPort: "6379", protocol: "tcp" }],
    env: [],
    volumes: [{ hostPath: "", containerPath: "/data" }],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  // Database Management
  {
    id: "adminer",
    name: "Adminer",
    description: "Database management tool with web UI",
    category: "Database Management",
    image: "adminer",
    tag: "latest",
    ports: [{ hostPort: "8081", containerPort: "8080", protocol: "tcp" }],
    env: [],
    volumes: [],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  {
    id: "phpmyadmin",
    name: "phpMyAdmin",
    description: "Web-based MySQL/MariaDB administration tool",
    category: "Database Management",
    image: "phpmyadmin",
    tag: "latest",
    ports: [{ hostPort: "8082", containerPort: "80", protocol: "tcp" }],
    env: [{ key: "PMA_ARBITRARY", value: "1" }],
    volumes: [],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  // Monitoring
  {
    id: "grafana",
    name: "Grafana",
    description: "Open-source analytics and monitoring platform",
    category: "Monitoring",
    image: "grafana/grafana",
    tag: "latest",
    ports: [{ hostPort: "3000", containerPort: "3000", protocol: "tcp" }],
    env: [],
    volumes: [{ hostPath: "", containerPath: "/var/lib/grafana" }],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  {
    id: "prometheus",
    name: "Prometheus",
    description: "Systems monitoring and alerting toolkit",
    category: "Monitoring",
    image: "prom/prometheus",
    tag: "latest",
    ports: [{ hostPort: "9090", containerPort: "9090", protocol: "tcp" }],
    env: [],
    volumes: [{ hostPath: "", containerPath: "/prometheus" }],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  // Message Queues
  {
    id: "rabbitmq",
    name: "RabbitMQ",
    description: "Open-source message broker with management UI",
    category: "Message Queues",
    image: "rabbitmq",
    tag: "3-management",
    ports: [
      { hostPort: "5672", containerPort: "5672", protocol: "tcp" },
      { hostPort: "15672", containerPort: "15672", protocol: "tcp" },
    ],
    env: [
      { key: "RABBITMQ_DEFAULT_USER", value: "admin" },
      { key: "RABBITMQ_DEFAULT_PASS", value: "changeme" },
    ],
    volumes: [{ hostPath: "", containerPath: "/var/lib/rabbitmq" }],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  // Search
  {
    id: "elasticsearch",
    name: "Elasticsearch",
    description: "Distributed search and analytics engine",
    category: "Search",
    image: "elasticsearch",
    tag: "8.12.0",
    ports: [
      { hostPort: "9200", containerPort: "9200", protocol: "tcp" },
      { hostPort: "9300", containerPort: "9300", protocol: "tcp" },
    ],
    env: [
      { key: "discovery.type", value: "single-node" },
      { key: "xpack.security.enabled", value: "false" },
    ],
    volumes: [
      { hostPath: "", containerPath: "/usr/share/elasticsearch/data" },
    ],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  // Time Series
  {
    id: "influxdb",
    name: "InfluxDB",
    description: "Time series database for metrics and events",
    category: "Time Series",
    image: "influxdb",
    tag: "2",
    ports: [{ hostPort: "8086", containerPort: "8086", protocol: "tcp" }],
    env: [],
    volumes: [{ hostPath: "", containerPath: "/var/lib/influxdb2" }],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
  // Reverse Proxies
  {
    id: "traefik",
    name: "Traefik",
    description: "Modern reverse proxy and load balancer",
    category: "Reverse Proxies",
    image: "traefik",
    tag: "v3.0",
    ports: [
      { hostPort: "80", containerPort: "80", protocol: "tcp" },
      { hostPort: "8080", containerPort: "8080", protocol: "tcp" },
    ],
    env: [],
    volumes: [],
    restartPolicy: "unless-stopped",
    networkMode: "bridge",
  },
];

export const templateCategories = [
  ...new Set(containerTemplates.map((t) => t.category)),
];
