'use client';

import { useRef, useMemo } from 'react';
import { Canvas, useFrame } from '@react-three/fiber';
import { OrbitControls, Html, Float, Line } from '@react-three/drei';
import * as THREE from 'three';
import { SACRED_DOMAINS, type DomainKey } from '@/lib/constants';

// --- 3D Components ---

function NexusNode() {
  const meshRef = useRef<THREE.Mesh>(null);
  const glowRef = useRef<THREE.Mesh>(null);

  useFrame(({ clock }) => {
    const t = clock.getElapsedTime();
    if (meshRef.current) {
      meshRef.current.scale.setScalar(1 + Math.sin(t * 2) * 0.03);
    }
    if (glowRef.current) {
      glowRef.current.scale.setScalar(1.5 + Math.sin(t * 1.5) * 0.1);
      (glowRef.current.material as THREE.MeshBasicMaterial).opacity = 0.08 + Math.sin(t) * 0.03;
    }
  });

  return (
    <group position={[0, 0, 0]}>
      {/* Glow sphere */}
      <mesh ref={glowRef}>
        <sphereGeometry args={[1.2, 32, 32]} />
        <meshBasicMaterial color="#aba3ff" transparent opacity={0.08} />
      </mesh>

      {/* Core sphere */}
      <mesh ref={meshRef}>
        <sphereGeometry args={[0.5, 64, 64]} />
        <meshStandardMaterial
          color="#aba3ff"
          emissive="#aba3ff"
          emissiveIntensity={0.6}
          roughness={0.2}
          metalness={0.8}
        />
      </mesh>

      <Html center distanceFactor={8} style={{ pointerEvents: 'none' }}>
        <div className="text-center whitespace-nowrap">
          <p className="font-headline text-xs text-primary font-bold tracking-wider">NEXUS</p>
        </div>
      </Html>
    </group>
  );
}

function DomainNode({
  domain,
  position,
}: {
  domain: DomainKey;
  position: [number, number, number];
}) {
  const config = SACRED_DOMAINS[domain];
  const meshRef = useRef<THREE.Mesh>(null);
  const color = new THREE.Color(config.color);

  useFrame(({ clock }) => {
    const t = clock.getElapsedTime();
    if (meshRef.current) {
      meshRef.current.position.y = position[1] + Math.sin(t * 0.8 + position[0]) * 0.15;
    }
  });

  return (
    <Float speed={1.5} floatIntensity={0.3}>
      <group position={position}>
        {/* Glow */}
        <mesh>
          <sphereGeometry args={[0.45, 16, 16]} />
          <meshBasicMaterial color={color} transparent opacity={0.1} />
        </mesh>

        {/* Core */}
        <mesh ref={meshRef}>
          <sphereGeometry args={[0.25, 32, 32]} />
          <meshStandardMaterial
            color={color}
            emissive={color}
            emissiveIntensity={0.5}
            roughness={0.3}
            metalness={0.6}
          />
        </mesh>

        <Html center distanceFactor={8} style={{ pointerEvents: 'none' }}>
          <div className="text-center whitespace-nowrap mt-8">
            <p className="text-[10px] font-bold font-headline tracking-wider uppercase" style={{ color: config.color }}>
              {config.label}
            </p>
          </div>
        </Html>
      </group>
    </Float>
  );
}

function ConnectionLine({
  start,
  end,
  color = '#aba3ff',
}: {
  start: [number, number, number];
  end: [number, number, number];
  color?: string;
}) {
  const points = useMemo(() => {
    const s = new THREE.Vector3(...start);
    const e = new THREE.Vector3(...end);
    const midpoint = s.clone().lerp(e, 0.5);
    midpoint.y += 0.3;

    const curve = new THREE.QuadraticBezierCurve3(s, midpoint, e);
    return curve.getPoints(32);
  }, [start, end]);

  return (
    <Line
      points={points}
      color={color}
      transparent
      opacity={0.15}
      lineWidth={1}
    />
  );
}

function ParticleField() {
  const count = 200;
  const positions = useMemo(() => {
    const pos = new Float32Array(count * 3);
    for (let i = 0; i < count; i++) {
      pos[i * 3] = (Math.random() - 0.5) * 15;
      pos[i * 3 + 1] = (Math.random() - 0.5) * 15;
      pos[i * 3 + 2] = (Math.random() - 0.5) * 15;
    }
    return pos;
  }, []);

  const pointsRef = useRef<THREE.Points>(null);

  useFrame(({ clock }) => {
    if (pointsRef.current) {
      pointsRef.current.rotation.y = clock.getElapsedTime() * 0.02;
    }
  });

  return (
    <points ref={pointsRef}>
      <bufferGeometry>
        <bufferAttribute
          attach="attributes-position"
          args={[positions, 3]}
        />
      </bufferGeometry>
      <pointsMaterial color="#aba3ff" size={0.02} transparent opacity={0.4} sizeAttenuation />
    </points>
  );
}

// --- Domain positions in 3D space (hexagonal layout) ---
const DOMAIN_POSITIONS: Record<DomainKey, [number, number, number]> = {
  goals: [0, 3, 0],
  finance: [2.6, 1.5, 0],
  projects: [2.6, -1.5, 0],
  people: [0, -3, 0],
  personal: [-2.6, -1.5, 0],
  knowledge: [-2.6, 1.5, 0],
};

export function BrainScene() {
  const domainKeys = Object.keys(SACRED_DOMAINS) as DomainKey[];

  return (
    <Canvas
      camera={{ position: [0, 0, 8], fov: 60 }}
      style={{ background: 'transparent' }}
      gl={{ alpha: true, antialias: true }}
    >
      <ambientLight intensity={0.3} />
      <pointLight position={[5, 5, 5]} intensity={0.5} color="#aba3ff" />
      <pointLight position={[-5, -3, 3]} intensity={0.3} color="#5aa7fc" />

      <NexusNode />

      {domainKeys.map((key) => (
        <DomainNode key={key} domain={key} position={DOMAIN_POSITIONS[key]} />
      ))}

      {/* Connection lines from nexus to each domain */}
      {domainKeys.map((key) => (
        <ConnectionLine
          key={`nexus-${key}`}
          start={[0, 0, 0]}
          end={DOMAIN_POSITIONS[key]}
          color={SACRED_DOMAINS[key].color}
        />
      ))}

      {/* Cross-domain connections */}
      <ConnectionLine start={DOMAIN_POSITIONS.goals} end={DOMAIN_POSITIONS.finance} color="#aba3ff" />
      <ConnectionLine start={DOMAIN_POSITIONS.projects} end={DOMAIN_POSITIONS.knowledge} color="#aba3ff" />
      <ConnectionLine start={DOMAIN_POSITIONS.personal} end={DOMAIN_POSITIONS.people} color="#aba3ff" />

      <ParticleField />

      <OrbitControls
        enablePan={false}
        minDistance={4}
        maxDistance={14}
        autoRotate
        autoRotateSpeed={0.3}
      />
    </Canvas>
  );
}
