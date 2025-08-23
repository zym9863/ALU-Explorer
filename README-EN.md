# ALU Explorer - Arithmetic Logic Unit Browser

English | [中文](./README.md)

An interactive Arithmetic Logic Unit (ALU) learning tool that helps users understand the underlying principles of computer operations.

## Features

### 🧮 Integer Operations Visualization
- Support for binary, decimal, and hexadecimal input
- Addition, subtraction, multiplication, and division operations
- Step-by-step animated computation process
- Real-time number base conversion tool

### ⚡ Interactive Circuit Simulation
- Visualized logic gate design
- Signal propagation process animation
- Predefined circuit templates (half-adder, full-adder, comparator)
- Real-time circuit state monitoring

## Technology Stack

- **Backend**: Rust + Axum
- **Frontend**: Svelte + TypeScript + Vite
- **Deployment**: Docker + Docker Compose
- **Package Management**: pnpm (frontend) + Cargo (backend)

## Quick Start

### Using Docker (Recommended)

1. Clone the project
```bash
git clone https://github.com/zym9863/ALU-Explorer.git
cd ALU-Explorer
```

2. Build and run
```bash
docker-compose up --build
```

3. Access the application
Open your browser and visit http://localhost:3000

### Local Development

#### Prerequisites
- Node.js 18+
- Rust 1.75+
- pnpm

#### Backend Development
```bash
cd backend
cargo run
```

#### Frontend Development
```bash
cd frontend
pnpm install
pnpm run dev
```

## Project Structure

```
ALU-Explorer/
├── backend/                 # Rust backend
│   ├── src/
│   │   ├── handlers/       # API handlers
│   │   ├── models/         # Data models
│   │   ├── services/       # Business logic
│   │   ├── utils/          # Utility functions
│   │   └── main.rs         # Entry point
│   └── Cargo.toml
├── frontend/               # Svelte frontend
│   ├── src/
│   │   ├── components/     # UI components
│   │   ├── pages/          # Page components
│   │   ├── types/          # TypeScript types
│   │   └── routes.ts       # Route configuration
│   └── package.json
├── Dockerfile              # Multi-stage build configuration
├── docker-compose.yml      # Docker Compose configuration
└── README.md
```

## API Endpoints

### Arithmetic Operations
- `POST /api/arithmetic/calculate` - Execute arithmetic operations and return steps

### Circuit Simulation
- `GET /api/circuit/gates` - Get available logic gates
- `POST /api/circuit/simulate` - Simulate circuit execution

### System
- `GET /api/health` - Health check

## Learning Objectives

- Understand binary, decimal, and hexadecimal number systems
- Master computer implementation of basic arithmetic operations
- Learn the working principles of digital logic circuits
- Understand signal propagation between logic gates

## Contributing

1. Fork the project
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Create a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Thanks to all developers contributing to digital logic education
- Special thanks to the open source community for excellent tools and libraries