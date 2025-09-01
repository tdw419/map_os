from __future__ import annotations

import time
from typing import List, Tuple, Dict, Any

import numpy as np


class PixelSubstrateEngine:
    """
    Core engine for animated pixel substrate with immutable foundation
    and mutable evolution driven by a frame-based state machine.
    """

    def __init__(self, width: int = 800, height: int = 600, fps: int = 60) -> None:
        self.width = width
        self.height = height
        self.fps = fps
        self.frame_time = 1.0 / fps

        # Initialize pixel substrate: H x W x RGBA
        self.substrate = np.zeros((height, width, 4), dtype=np.uint8)

        # Core immutable pixels (Foundation Pixel Core - FPC)
        self.core_pixels = self._initialize_core_pixels()

        # Animation state
        self.frame_count = 0
        self.hex_counter = 0x00
        self.running = False

        # Evolution rules (placeholder for future expansion)
        self.mutation_rules: Dict[str, Any] = {}
        self.evolution_log: List[str] = []

    def _initialize_core_pixels(self) -> Dict[Tuple[int, int], np.ndarray]:
        """Initialize immutable foundation pixels that never change."""
        core_pixels: Dict[Tuple[int, int], np.ndarray] = {}

        # Create a 3x3 foundation block at center (red)
        center_x, center_y = self.width // 2, self.height // 2

        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                x, y = center_x + dx, center_y + dy
                # RGBA: Red=255, Green=0, Blue=0, Alpha=255
                core_pixels[(x, y)] = np.array([255, 0, 0, 255], dtype=np.uint8)

        return core_pixels

    def _apply_core_pixels(self) -> None:
        """Apply immutable core pixels to substrate (never changes)."""
        for (x, y), color in self.core_pixels.items():
            if 0 <= x < self.width and 0 <= y < self.height:
                self.substrate[y, x] = color

    def _hex_state_machine(self) -> None:
        """Process current hex state and trigger mutations."""
        if self.hex_counter == 0x00:
            # Initial state - establish basic pattern
            self._create_initial_pattern()
        elif self.hex_counter == 0x01:
            # Add first mutation rule
            self._add_binary_addition_pattern()
        elif self.hex_counter == 0x02:
            # Expand pattern outward
            self._expand_pattern_radius()
        elif self.hex_counter & 0x0F == 0x0F:
            # Every 16th step - major evolution
            self._trigger_expansion()
        else:
            # Default evolution step
            self._apply_evolution_rules()

        # Increment hex counter (automatic progression)
        self.hex_counter = (self.hex_counter + 1) & 0xFFFF

    def _create_initial_pattern(self) -> None:
        """Create initial mutable pixel pattern around core."""
        center_x, center_y = self.width // 2, self.height // 2

        # Create blue ring around red core
        for angle in np.linspace(0, 2 * np.pi, 8, endpoint=False):
            x = int(center_x + 3 * np.cos(angle))
            y = int(center_y + 3 * np.sin(angle))
            if 0 <= x < self.width and 0 <= y < self.height:
                self.substrate[y, x] = [0, 0, 255, 255]  # Blue

        self.evolution_log.append(
            f"Frame {self.frame_count}: Initial pattern created"
        )

    def _add_binary_addition_pattern(self) -> None:
        """Add visual representation of binary addition."""
        center_x, center_y = self.width // 2, self.height // 2

        # Create input A (green pixels)
        for i in range(3):
            x, y = center_x - 10, center_y - 1 + i
            if 0 <= x < self.width and 0 <= y < self.height:
                self.substrate[y, x] = [0, 255, 0, 255]  # Green

        # Create input B (yellow pixels)
        for i in range(3):
            x, y = center_x - 7, center_y - 1 + i
            if 0 <= x < self.width and 0 <= y < self.height:
                self.substrate[y, x] = [255, 255, 0, 255]  # Yellow

        # Create output (cyan pixels)
        for i in range(4):
            x, y = center_x - 4, center_y - 1 + i
            if 0 <= x < self.width and 0 <= y < self.height:
                self.substrate[y, x] = [0, 255, 255, 255]  # Cyan

        self.evolution_log.append(
            f"Frame {self.frame_count}: Binary addition pattern added"
        )

    def _expand_pattern_radius(self) -> None:
        """Expand existing patterns outward."""
        center_x, center_y = self.width // 2, self.height // 2
        radius = 5 + (self.hex_counter // 4)

        for angle in np.linspace(0, 2 * np.pi, 16, endpoint=False):
            x = int(center_x + radius * np.cos(angle))
            y = int(center_y + radius * np.sin(angle))
            if 0 <= x < self.width and 0 <= y < self.height:
                # Color based on hex counter
                color_val = (self.hex_counter * 16) % 256
                self.substrate[y, x] = [color_val, 128, 255 - color_val, 255]

    def _trigger_expansion(self) -> None:
        """Major evolution trigger every 16 steps."""
        center_x, center_y = self.width // 2, self.height // 2
        expansion_level = self.hex_counter // 16

        # Create secondary cores
        for i in range(expansion_level):
            offset = 20 * (i + 1)
            for dx, dy in ((offset, 0), (-offset, 0), (0, offset), (0, -offset)):
                x, y = center_x + dx, center_y + dy
                if 0 <= x < self.width and 0 <= y < self.height:
                    self.substrate[y, x] = [255, 128, 0, 255]  # Orange secondary cores

        self.evolution_log.append(
            f"Frame {self.frame_count}: Major expansion triggered"
        )

    def _apply_evolution_rules(self) -> None:
        """Apply general evolution rules based on current state.

        Implements simple cellular automata-like rules:
        - Birth: empty cell with 3 colored neighbors becomes alive (gray)
        - Death: live cell with <2 or >3 neighbors becomes empty
        """
        temp_substrate = self.substrate.copy()

        # Iterate avoiding borders to simplify neighbor checks
        for y in range(1, self.height - 1):
            for x in range(1, self.width - 1):
                # Skip core pixels (immutable)
                if (x, y) in self.core_pixels:
                    continue

                # Count colored neighbors (non-zero RGB sum)
                neighbors = 0
                for dy in (-1, 0, 1):
                    for dx in (-1, 0, 1):
                        if dx == 0 and dy == 0:
                            continue
                        nx, ny = x + dx, y + dy
                        if int(np.sum(self.substrate[ny, nx][:3])) > 0:
                            neighbors += 1

                # Evolution rules
                if neighbors == 3 and int(np.sum(self.substrate[y, x][:3])) == 0:
                    # Birth: empty cell with 3 neighbors becomes alive
                    temp_substrate[y, x] = [128, 128, 128, 255]
                elif neighbors < 2 or neighbors > 3:
                    # Death: underpopulation or overpopulation
                    if int(np.sum(self.substrate[y, x][:3])) > 0:
                        temp_substrate[y, x] = [0, 0, 0, 0]

        self.substrate = temp_substrate

    def animate_frame(self) -> np.ndarray:
        """Process one animation frame and return a copy of the buffer."""
        # Clear substrate (except core pixels)
        self.substrate.fill(0)

        # Always apply immutable core pixels first
        self._apply_core_pixels()

        # Process hex state machine
        self._hex_state_machine()

        # Increment frame counter
        self.frame_count += 1

        return self.substrate.copy()

    def run_animation(self, duration: float = 10.0) -> None:
        """Run the animation for the specified duration (seconds)."""
        self.running = True
        start_time = time.time()

        print(f"Starting pixel substrate animation at {self.fps} FPS")
        print(f"Substrate size: {self.width}x{self.height}")
        print(f"Core pixels established at: {list(self.core_pixels.keys())}")
        print("-" * 50)

        while self.running and (time.time() - start_time) < duration:
            frame_start = time.time()

            # Process one evolution step
            frame_data = self.animate_frame()

            # Print evolution status every 60 frames (approx 1 second at 60 FPS)
            if self.frame_count % max(self.fps, 1) == 0:
                active_pixels = int(np.sum(np.sum(frame_data[:, :, :3], axis=2) > 0))
                print(
                    f"Frame {self.frame_count}: Hex={hex(self.hex_counter)}, "
                    f"Active pixels={active_pixels}, "
                    f"Evolution steps={len(self.evolution_log)}"
                )

            # Maintain frame rate
            elapsed = time.time() - frame_start
            if elapsed < self.frame_time:
                time.sleep(self.frame_time - elapsed)

        print(f"\nAnimation completed after {self.frame_count} frames")
        print("Evolution log:")
        for entry in self.evolution_log[-10:]:  # Show last 10 entries
            print(f"  {entry}")

    def get_substrate_state(self) -> Dict[str, Any]:
        """Get current state for persistence/recovery."""
        return {
            "hex_counter": int(self.hex_counter),
            "frame_count": int(self.frame_count),
            "substrate": self.substrate.tolist(),
            "evolution_log": list(self.evolution_log),
            "core_pixels": {f"{x},{y}": color.tolist() for (x, y), color in self.core_pixels.items()},
        }

    def load_substrate_state(self, state: Dict[str, Any]) -> None:
        """Load state for session recovery."""
        self.hex_counter = int(state["hex_counter"])
        self.frame_count = int(state["frame_count"])
        self.substrate = np.array(state["substrate"], dtype=np.uint8)
        self.evolution_log = list(state.get("evolution_log", []))
        print(
            f"Substrate state recovered: Frame {self.frame_count}, Hex {hex(self.hex_counter)}"
        )


def demo_pixel_substrate() -> PixelSubstrateEngine:
    """Demonstrate the pixel substrate animation engine."""
    print("=== PIXEL SUBSTRATE ANIMATION ENGINE DEMO ===")

    # Create engine with a modest size for quick demos
    engine = PixelSubstrateEngine(width=100, height=100, fps=30)

    # Run animation for a short demo window
    engine.run_animation(duration=3.0)  # 3 second demo

    # Show final state
    final_state = engine.get_substrate_state()
    print(f"\nFinal state: {len(final_state['evolution_log'])} evolution steps")

    return engine


if __name__ == "__main__":
    demo_pixel_substrate()

