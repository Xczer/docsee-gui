export interface SwarmInfo {
	id: string;
	created_at: string;
	updated_at: string;
	version: number;
	node_addr: string;
	node_id: string;
	is_manager: boolean;
	managers: number;
	nodes: number;
}

export interface SwarmNode {
	id: string;
	hostname: string;
	status: string;
	availability: string;
	role: string;
	engine_version: string;
	ip_address: string;
	os: string;
	architecture: string;
}

export interface SwarmService {
	id: string;
	name: string;
	image: string;
	replicas: number;
	replicas_running: number;
	ports: SwarmServicePort[];
	created_at: string;
	updated_at: string;
	labels: Record<string, string>;
	mode: string;
}

export interface SwarmServicePort {
	target_port: number;
	published_port: number;
	protocol: string;
	publish_mode: string;
}

export interface SwarmStack {
	name: string;
	services: number;
	orchestrator: string;
}
