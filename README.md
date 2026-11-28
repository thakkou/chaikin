# Chaikin's Algorithm

## Description

This project is an interactive visualization of **Chaikin's Corner Cutting Algorithm**, implemented in Rust using the [Macroquad](https://github.com/not-fl3/macroquad) library.

The application allows users to create a curve by placing control points on a canvas using the mouse. It then applies Chaikin's algorithm step by step to progressively smooth the curve through an animation.

The animation performs **7 iterations** and then restarts from the original control points.

## Features

- **Interactive Canvas:** Add control points using the left mouse button.
- **Visible Control Points:** Each selected point is displayed as a small circle.
- **Curve Visualization:** Connects control points to create an initial curve.
- **Chaikin's Algorithm:** Applies the corner-cutting algorithm to generate smoother curves.
- **Step-by-Step Animation:** Displays each iteration for one second.
- **Automatic Restart:** Restarts the animation after the seventh iteration.
- **Keyboard Controls:** Start the animation or exit the application using the keyboard.

## How Chaikin's Algorithm Works

Chaikin's algorithm smooths a polygonal curve by cutting off its corners.

For every pair of consecutive points \(P_1\) and \(P_2\), two new points are calculated:

**Q (25%):**

\[
Q = 0.75P_1 + 0.25P_2
\]

**R (75%):**

\[
R = 0.25P_1 + 0.75P_2
\]

These new points replace the sharp corners progressively, producing a smoother curve after each iteration.

This implementation preserves the first and last control points.

## Controls

| Input | Action |
|---|---|
| Left Mouse Button | Add a control point |
| Enter | Start the animation |
| Escape | Exit the application |

## Requirements

- Rust
- Cargo

## Installation and Execution

Clone the repository:

```bash
git clone <repository-url>
```

Navigate to the project directory:

```bash
cd <project-directory>
```

Run the application:

```bash
cargo run
```

## Running Tests

The project includes unit tests to verify the implementation of Chaikin's algorithm.

Run the tests using:

```bash
cargo test
```

### Tests Coverage

The unit tests verify:

1. **Coordinate Calculation:** Checks whether the new points are correctly calculated at 25% and 75% between consecutive points.
2. **Point Count:** Verifies that each iteration produces the expected number of points.
3. **Edge Cases:** Ensures that the algorithm handles:
   - Empty input (0 points).
   - A single point.
   - Two control points.

## Technologies

- **Rust:** Programming language.
- **Macroquad:** Lightweight library for graphics, rendering, and input handling.

## Algorithm Configuration

| Parameter | Value |
|---|---|
| Number of iterations | 7 |
| Corner cutting positions | 25% and 75% |
| Animation duration per iteration | 1 second |
| Curve type | Open curve |
| Endpoint handling | Preserved |

