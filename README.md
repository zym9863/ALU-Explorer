# ALU Explorer - 算术逻辑单元浏览器

[English](./README-EN.md) | 中文


一个交互式的算术逻辑单元(ALU)学习工具，帮助用户理解计算机底层运算原理。

## 功能特性

### 🧮 整数运算可视化
- 支持二进制、十进制、十六进制输入
- 加法、减法、乘法、除法运算
- 分步骤动画展示计算过程
- 实时进制转换工具

### ⚡ 电路交互式模拟
- 可视化逻辑门设计
- 信号传播过程动画
- 预定义电路模板（半加器、全加器、比较器）
- 实时电路状态监控

## 技术栈

- **后端**: Rust + Axum
- **前端**: Svelte + TypeScript + Vite
- **部署**: Docker + Docker Compose
- **包管理**: pnpm (前端) + Cargo (后端)

## 快速开始

### 使用 Docker (推荐)

1. 克隆项目
```bash
git clone https://github.com/zym9863/ALU-Explorer.git
cd ALU-Explorer
```

2. 构建并运行
```bash
docker-compose up --build
```

3. 访问应用
打开浏览器访问 http://localhost:3000

### 本地开发

#### 前置要求
- Node.js 18+
- Rust 1.75+
- pnpm

#### 后端开发
```bash
cd backend
cargo run
```

#### 前端开发
```bash
cd frontend
pnpm install
pnpm run dev
```

## 项目结构

```
ALU-Explorer/
├── backend/                 # Rust 后端
│   ├── src/
│   │   ├── handlers/       # API 处理器
│   │   ├── models/         # 数据模型
│   │   ├── services/       # 业务逻辑
│   │   ├── utils/          # 工具函数
│   │   └── main.rs         # 入口文件
│   └── Cargo.toml
├── frontend/               # Svelte 前端
│   ├── src/
│   │   ├── components/     # UI 组件
│   │   ├── pages/          # 页面组件
│   │   ├── types/          # TypeScript 类型
│   │   └── routes.ts       # 路由配置
│   └── package.json
├── Dockerfile              # 多阶段构建配置
├── docker-compose.yml      # Docker Compose 配置
└── README.md
```

## API 接口

### 算术运算
- `POST /api/arithmetic/calculate` - 执行算术运算并返回步骤

### 电路模拟
- `GET /api/circuit/gates` - 获取可用逻辑门
- `POST /api/circuit/simulate` - 模拟电路运行

### 系统
- `GET /api/health` - 健康检查

## 学习目标

- 理解二进制、十进制、十六进制数字系统
- 掌握基本算术运算的计算机实现
- 学习数字逻辑电路的工作原理
- 了解信号在逻辑门间的传播过程

## 贡献指南

1. Fork 项目
2. 创建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 创建 Pull Request

## 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情。

## 致谢

- 感谢所有为数字逻辑教育做出贡献的开发者
- 特别感谢开源社区提供的优秀工具和库
