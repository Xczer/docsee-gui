<script lang="ts">
	import { onMount, onDestroy } from "svelte";
	import type { Container } from "$lib/types/container";
	import type { Network } from "$lib/types/network";

	interface Props {
		containers: Container[];
		networks: Network[];
	}

	const { containers, networks }: Props = $props();

	let svgElement: SVGSVGElement;
	let width = $state(900);
	let height = $state(600);

	let viewBox = $state({ x: 0, y: 0, w: 900, h: 600 });
	let isPanning = $state(false);
	let panStart = $state({ x: 0, y: 0 });

	interface GraphNode {
		id: string;
		label: string;
		status: string;
		type: "container" | "network";
		x: number;
		y: number;
		vx: number;
		vy: number;
		fx: number | null;
		fy: number | null;
		networkIds: string[];
	}

	interface GraphEdge {
		source: string;
		target: string;
		networkName: string;
	}

	let nodes = $state<GraphNode[]>([]);
	let edges = $state<GraphEdge[]>([]);
	let draggedNode = $state<string | null>(null);
	let animationFrameId: number | null = null;
	let isSimulating = $state(true);

	function buildGraph() {
		const newNodes: GraphNode[] = [];
		const newEdges: GraphEdge[] = [];
		const networkContainerMap = new Map<string, string[]>();

		// one node per container, random start pos so the sim can spread them out
		for (const container of containers) {
			const connectedNetworkIds: string[] = [];
			if (container.network_settings?.networks) {
				for (const [netName, netInfo] of Object.entries(
					container.network_settings.networks,
				)) {
					connectedNetworkIds.push(netInfo.network_id);
				}
			}

			const name =
				container.names[0]?.replace(/^\//, "") ||
				container.id.slice(0, 12);
			newNodes.push({
				id: container.id,
				label: name,
				status: container.state,
				type: "container",
				x: Math.random() * 600 + 150,
				y: Math.random() * 400 + 100,
				vx: 0,
				vy: 0,
				fx: null,
				fy: null,
				networkIds: connectedNetworkIds,
			});
		}

		// draw an edge between any two containers sitting on the same network
		for (const network of networks) {
			const containerIds = Object.keys(network.containers || {});
			if (containerIds.length < 2) continue; // nothing to connect

			for (let i = 0; i < containerIds.length; i++) {
				for (let j = i + 1; j < containerIds.length; j++) {
					const sourceId = containerIds[i];
					const targetId = containerIds[j];

					// both ends must actually be nodes we rendered
					const hasSource = newNodes.some((n) => n.id === sourceId);
					const hasTarget = newNodes.some((n) => n.id === targetId);

					if (hasSource && hasTarget) {
						// dont add A-B if B-A is already there
						const exists = newEdges.some(
							(e) =>
								(e.source === sourceId && e.target === targetId) ||
								(e.source === targetId && e.target === sourceId),
						);
						if (!exists) {
							newEdges.push({
								source: sourceId,
								target: targetId,
								networkName: network.name,
							});
						}
					}
				}
			}
		}

		nodes = newNodes;
		edges = newEdges;
	}

	// basic force-directed layout, runs on raf until it settles
	function simulate() {
		if (!isSimulating && draggedNode === null) return;

		const alpha = 0.3;
		const repulsionStrength = 8000;
		const springLength = 180;
		const springStrength = 0.04;
		const centerStrength = 0.01;
		const damping = 0.85;

		const centerX = viewBox.x + viewBox.w / 2;
		const centerY = viewBox.y + viewBox.h / 2;

		for (const node of nodes) {
			if (node.fx !== null && node.fy !== null) continue;

			let fx = 0;
			let fy = 0;

			// every node pushes every other node away (n^2 but node count is small)
			for (const other of nodes) {
				if (other.id === node.id) continue;
				const dx = node.x - other.x;
				const dy = node.y - other.y;
				const distSq = dx * dx + dy * dy;
				const dist = Math.sqrt(distSq) || 1;

				if (dist < 400) {
					const force = repulsionStrength / distSq;
					fx += (dx / dist) * force;
					fy += (dy / dist) * force;
				}
			}

			// edges pull connected nodes toward the rest length
			for (const edge of edges) {
				let otherId: string | null = null;
				if (edge.source === node.id) otherId = edge.target;
				else if (edge.target === node.id) otherId = edge.source;
				if (!otherId) continue;

				const other = nodes.find((n) => n.id === otherId);
				if (!other) continue;

				const dx = other.x - node.x;
				const dy = other.y - node.y;
				const dist = Math.sqrt(dx * dx + dy * dy) || 1;
				const displacement = dist - springLength;

				fx += (dx / dist) * displacement * springStrength;
				fy += (dy / dist) * displacement * springStrength;
			}

			// gentle tug to center so stuff doesnt drift off screen
			fx += (centerX - node.x) * centerStrength;
			fy += (centerY - node.y) * centerStrength;

			node.vx = (node.vx + fx * alpha) * damping;
			node.vy = (node.vy + fy * alpha) * damping;
			node.x += node.vx;
			node.y += node.vy;
		}

		// once everything is basically still, stop burning cpu
		const totalEnergy = nodes.reduce(
			(sum, n) => sum + n.vx * n.vx + n.vy * n.vy,
			0,
		);
		if (totalEnergy < 0.01 && draggedNode === null) {
			isSimulating = false;
		}

		// reassign so svelte picks up the mutation, warna reactive nahi hota
		nodes = [...nodes];

		if (isSimulating || draggedNode !== null) {
			animationFrameId = requestAnimationFrame(simulate);
		}
	}

	function getStatusColor(status: string): string {
		switch (status) {
			case "running":
				return "#22c55e";
			case "paused":
				return "#eab308";
			case "restarting":
				return "#f97316";
			case "exited":
			case "dead":
				return "#6b7280";
			case "created":
				return "#3b82f6";
			default:
				return "#6b7280";
		}
	}

	function getStatusBgColor(status: string): string {
		switch (status) {
			case "running":
				return "#dcfce7";
			case "paused":
				return "#fef9c3";
			case "restarting":
				return "#ffedd5";
			case "exited":
			case "dead":
				return "#f3f4f6";
			case "created":
				return "#dbeafe";
			default:
				return "#f3f4f6";
		}
	}

	function handleMouseDown(e: MouseEvent) {
		if (draggedNode) return;
		isPanning = true;
		panStart = { x: e.clientX, y: e.clientY };
	}

	function handleMouseMove(e: MouseEvent) {
		if (draggedNode) {
			const node = nodes.find((n) => n.id === draggedNode);
			if (node && svgElement) {
				const rect = svgElement.getBoundingClientRect();
				const scaleX = viewBox.w / rect.width;
				const scaleY = viewBox.h / rect.height;
				node.fx = viewBox.x + (e.clientX - rect.left) * scaleX;
				node.fy = viewBox.y + (e.clientY - rect.top) * scaleY;
				node.x = node.fx;
				node.y = node.fy;
				node.vx = 0;
				node.vy = 0;
				nodes = [...nodes];
			}
			return;
		}

		if (isPanning) {
			const rect = svgElement.getBoundingClientRect();
			const scaleX = viewBox.w / rect.width;
			const scaleY = viewBox.h / rect.height;
			const dx = (e.clientX - panStart.x) * scaleX;
			const dy = (e.clientY - panStart.y) * scaleY;

			viewBox = {
				...viewBox,
				x: viewBox.x - dx,
				y: viewBox.y - dy,
			};
			panStart = { x: e.clientX, y: e.clientY };
		}
	}

	function handleMouseUp() {
		if (draggedNode) {
			const node = nodes.find((n) => n.id === draggedNode);
			if (node) {
				node.fx = null;
				node.fy = null;
			}
			draggedNode = null;
			isSimulating = true;
			animationFrameId = requestAnimationFrame(simulate);
		}
		isPanning = false;
	}

	function handleNodeMouseDown(e: MouseEvent, nodeId: string) {
		e.stopPropagation();
		draggedNode = nodeId;
		const node = nodes.find((n) => n.id === nodeId);
		if (node && svgElement) {
			const rect = svgElement.getBoundingClientRect();
			const scaleX = viewBox.w / rect.width;
			const scaleY = viewBox.h / rect.height;
			node.fx = viewBox.x + (e.clientX - rect.left) * scaleX;
			node.fy = viewBox.y + (e.clientY - rect.top) * scaleY;
		}
		isSimulating = true;
		animationFrameId = requestAnimationFrame(simulate);
	}

	function handleWheel(e: WheelEvent) {
		e.preventDefault();
		const zoomFactor = e.deltaY > 0 ? 1.1 : 0.9;
		const rect = svgElement.getBoundingClientRect();
		const mouseX = viewBox.x + ((e.clientX - rect.left) / rect.width) * viewBox.w;
		const mouseY = viewBox.y + ((e.clientY - rect.top) / rect.height) * viewBox.h;

		const newW = viewBox.w * zoomFactor;
		const newH = viewBox.h * zoomFactor;
		const newX = mouseX - ((mouseX - viewBox.x) / viewBox.w) * newW;
		const newY = mouseY - ((mouseY - viewBox.y) / viewBox.h) * newH;

		viewBox = { x: newX, y: newY, w: newW, h: newH };
	}

	function resetView() {
		viewBox = { x: 0, y: 0, w: 900, h: 600 };
		isSimulating = true;
		buildGraph();
		animationFrameId = requestAnimationFrame(simulate);
	}

	function truncateLabel(label: string, maxLen: number = 18): string {
		if (label.length <= maxLen) return label;
		return label.slice(0, maxLen - 1) + "\u2026";
	}

	// rebuild + restart sim whenever containers/networks change
	$effect(() => {
		if (containers.length > 0 || networks.length > 0) {
			buildGraph();
			isSimulating = true;
			if (animationFrameId) cancelAnimationFrame(animationFrameId);
			animationFrameId = requestAnimationFrame(simulate);
		}
	});

	let containerEl: HTMLDivElement;

	onMount(() => {
		const observer = new ResizeObserver((entries) => {
			for (const entry of entries) {
				width = entry.contentRect.width;
				height = Math.max(400, entry.contentRect.height);
			}
		});
		if (containerEl) observer.observe(containerEl);
		return () => observer.disconnect();
	});

	onDestroy(() => {
		if (animationFrameId) cancelAnimationFrame(animationFrameId);
	});
</script>

<div bind:this={containerEl} class="w-full h-full min-h-[400px] relative">
	<div
		class="absolute top-2 left-2 z-10 bg-background/90 backdrop-blur border rounded-lg p-3 text-xs space-y-1.5"
	>
		<div class="font-medium mb-2">Status</div>
		<div class="flex items-center gap-2">
			<span class="h-3 w-3 rounded-full" style="background: #22c55e"></span>
			Running
		</div>
		<div class="flex items-center gap-2">
			<span class="h-3 w-3 rounded-full" style="background: #eab308"></span>
			Paused
		</div>
		<div class="flex items-center gap-2">
			<span class="h-3 w-3 rounded-full" style="background: #6b7280"></span>
			Stopped
		</div>
		<div class="flex items-center gap-2">
			<span class="h-3 w-3 rounded-full" style="background: #3b82f6"></span>
			Created
		</div>
		<div class="border-t pt-1.5 mt-1.5">
			<div class="text-muted-foreground">Lines = shared network</div>
		</div>
	</div>

	<div
		class="absolute top-2 right-2 z-10 flex gap-1"
	>
		<button
			class="bg-background/90 backdrop-blur border rounded-md px-2 py-1 text-xs hover:bg-muted transition-colors"
			onclick={resetView}
		>
			Reset View
		</button>
	</div>

	<div
		class="absolute bottom-2 left-2 z-10 text-xs text-muted-foreground bg-background/80 backdrop-blur border rounded px-2 py-1"
	>
		{nodes.length} containers
		{#if edges.length > 0}
			&middot; {edges.length} connections
		{/if}
		&middot; Scroll to zoom, drag to pan
	</div>

	<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
	<svg
		bind:this={svgElement}
		{width}
		{height}
		viewBox="{viewBox.x} {viewBox.y} {viewBox.w} {viewBox.h}"
		class="w-full h-full cursor-grab"
		class:cursor-grabbing={isPanning}
		onmousedown={handleMouseDown}
		onmousemove={handleMouseMove}
		onmouseup={handleMouseUp}
		onmouseleave={handleMouseUp}
		onwheel={handleWheel}
		role="img"
		aria-label="Container dependency graph"
	>
		{#each edges as edge (edge.source + edge.target + edge.networkName)}
			{@const sourceNode = nodes.find((n) => n.id === edge.source)}
			{@const targetNode = nodes.find((n) => n.id === edge.target)}
			{#if sourceNode && targetNode}
				<line
					x1={sourceNode.x}
					y1={sourceNode.y}
					x2={targetNode.x}
					y2={targetNode.y}
					stroke="currentColor"
					stroke-opacity="0.2"
					stroke-width="1.5"
					stroke-dasharray="6,3"
				/>
				<text
					x={(sourceNode.x + targetNode.x) / 2}
					y={(sourceNode.y + targetNode.y) / 2 - 6}
					fill="currentColor"
					fill-opacity="0.4"
					font-size="9"
					text-anchor="middle"
				>
					{edge.networkName}
				</text>
			{/if}
		{/each}

		{#each nodes as node (node.id)}
			{@const statusColor = getStatusColor(node.status)}
			{@const bgColor = getStatusBgColor(node.status)}
			<g
				transform="translate({node.x}, {node.y})"
				onmousedown={(e) => handleNodeMouseDown(e, node.id)}
				class="cursor-pointer"
				role="button"
				tabindex="-1"
			>
				<rect
					x="-60"
					y="-22"
					width="120"
					height="44"
					rx="8"
					ry="8"
					fill={bgColor}
					stroke={statusColor}
					stroke-width="2"
					class="transition-colors"
				/>

				<circle cx="-46" cy="-6" r="4" fill={statusColor} />

				<text
					x="-36"
					y="-3"
					font-size="11"
					font-weight="600"
					fill="currentColor"
					dominant-baseline="middle"
				>
					{truncateLabel(node.label, 14)}
				</text>

				<text
					x="0"
					y="12"
					font-size="9"
					fill="currentColor"
					fill-opacity="0.6"
					text-anchor="middle"
				>
					{node.status}
				</text>
			</g>
		{/each}
	</svg>
</div>
