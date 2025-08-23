# ALU Explorer 部署指南

## 快速部署

### 使用 Docker (推荐)

1. **构建镜像**
```bash
docker build -t alu-explorer .
```

2. **运行容器**
```bash
docker run -p 3000:3000 alu-explorer
```

3. **使用 Docker Compose**
```bash
# 生产环境
docker-compose up -d

# 开发环境
docker-compose --profile dev up -d
```

### 本地开发部署

#### 后端 (Rust + Axum)

1. **安装依赖**
```bash
cd backend
cargo build
```

2. **运行服务器**
```bash
cargo run
```

服务器将在 http://localhost:3000 启动

#### 前端 (Svelte)

1. **安装依赖**
```bash
cd frontend
pnpm install
```

2. **开发模式**
```bash
pnpm run dev
```

3. **生产构建**
```bash
pnpm run build
```

## 环境要求

### 开发环境
- **Node.js**: 18.0+
- **Rust**: 1.75+
- **pnpm**: 最新版本

### 生产环境
- **Docker**: 20.0+
- **Docker Compose**: 2.0+

## 配置选项

### 环境变量

| 变量名 | 默认值 | 描述 |
|--------|--------|------|
| `RUST_LOG` | `info` | 日志级别 (debug, info, warn, error) |
| `PORT` | `3000` | 服务器端口 |

### 示例配置

```bash
# .env 文件
RUST_LOG=debug
PORT=3000
```

## API 端点

### 健康检查
- **GET** `/api/health` - 服务器状态检查

### 算术运算
- **POST** `/api/arithmetic/calculate` - 执行算术运算

请求体示例:
```json
{
  "operand1": "10",
  "operand2": "5",
  "input_base": "Decimal",
  "operation": "Add",
  "output_base": "Decimal"
}
```

### 电路模拟
- **GET** `/api/circuit/gates` - 获取可用逻辑门
- **POST** `/api/circuit/simulate` - 模拟电路运行

## 性能优化

### 前端优化
- 使用 Vite 进行快速构建
- 代码分割和懒加载
- 静态资源压缩

### 后端优化
- Rust 零成本抽象
- 异步处理
- 内存安全

### Docker 优化
- 多阶段构建减少镜像大小
- Alpine Linux 基础镜像
- 非 root 用户运行

## 监控和日志

### 健康检查
```bash
curl http://localhost:3000/api/health
```

### 日志查看
```bash
# Docker 容器日志
docker logs <container_id>

# Docker Compose 日志
docker-compose logs -f
```

## 故障排除

### 常见问题

1. **端口被占用**
   - 检查端口 3000 是否被其他服务占用
   - 修改 PORT 环境变量

2. **前端资源加载失败**
   - 确保前端已正确构建
   - 检查静态文件路径

3. **API 请求失败**
   - 检查后端服务是否正常运行
   - 验证 CORS 配置

### 调试模式

```bash
# 启用详细日志
RUST_LOG=debug cargo run

# 前端开发模式
pnpm run dev
```

## 安全考虑

### 生产部署
- 使用 HTTPS
- 配置防火墙
- 定期更新依赖

### Docker 安全
- 非 root 用户运行
- 最小权限原则
- 定期更新基础镜像

## 扩展和定制

### 添加新的运算类型
1. 在 `backend/src/models/arithmetic.rs` 中添加新的 `OperationType`
2. 在 `backend/src/services/arithmetic_service.rs` 中实现运算逻辑
3. 在前端添加相应的 UI 选项

### 添加新的逻辑门
1. 在 `backend/src/models/circuit.rs` 中添加新的 `GateType`
2. 在 `backend/src/services/circuit_service.rs` 中实现门逻辑
3. 更新前端的门信息显示

## 贡献指南

1. Fork 项目
2. 创建功能分支
3. 提交更改
4. 创建 Pull Request

## 许可证

MIT License - 详见 LICENSE 文件
