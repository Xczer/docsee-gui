export interface K8sContext {
	name: string;
	cluster: string;
	user: string;
	namespace: string | null;
	is_current: boolean;
}

export interface K8sNamespace {
	name: string;
	status: string;
	labels: Record<string, string>;
	creation_timestamp: string;
}

export interface K8sPodContainer {
	name: string;
	image: string;
	ready: boolean;
	restart_count: number;
	state: string;
}

export interface K8sPod {
	name: string;
	namespace: string;
	status: string;
	ready: string;
	restarts: number;
	age: string;
	node: string;
	ip: string;
	containers: K8sPodContainer[];
	creation_timestamp: string;
}

export interface K8sDeployment {
	name: string;
	namespace: string;
	replicas: number;
	ready_replicas: number;
	available_replicas: number;
	unavailable_replicas: number;
	strategy: string;
	age: string;
	creation_timestamp: string;
	labels: Record<string, string>;
}

export interface K8sServicePort {
	name: string | null;
	port: number;
	target_port: string;
	protocol: string;
	node_port: number | null;
}

export interface K8sService {
	name: string;
	namespace: string;
	service_type: string;
	cluster_ip: string;
	external_ip: string;
	ports: K8sServicePort[];
	age: string;
	creation_timestamp: string;
	selector: Record<string, string>;
}
