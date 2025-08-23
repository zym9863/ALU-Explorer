# 多阶段构建 Dockerfile for ALU Explorer
# 阶段1: 构建前端
FROM node:18-alpine AS frontend-builder

# 设置工作目录
WORKDIR /app/frontend

# 安装 pnpm
RUN npm install -g pnpm

# 复制前端依赖文件
COPY frontend/package.json frontend/pnpm-lock.yaml ./

# 安装依赖
RUN pnpm install --frozen-lockfile

# 复制前端源代码
COPY frontend/ ./

# 构建前端应用
RUN pnpm run build

# 阶段2: 构建后端
FROM rust:1.75-alpine AS backend-builder

# 安装必要的系统依赖
RUN apk add --no-cache musl-dev

# 设置工作目录
WORKDIR /app/backend

# 复制后端依赖文件
COPY backend/Cargo.toml backend/Cargo.lock ./

# 创建一个虚拟的 main.rs 来缓存依赖
RUN mkdir src && echo "fn main() {}" > src/main.rs

# 构建依赖（缓存层）
RUN cargo build --release
RUN rm src/main.rs

# 复制后端源代码
COPY backend/src ./src

# 重新构建应用（只编译源代码变更）
RUN touch src/main.rs && cargo build --release

# 阶段3: 运行时镜像
FROM alpine:3.18

# 安装运行时依赖
RUN apk add --no-cache ca-certificates

# 创建非root用户
RUN addgroup -g 1001 -S appgroup && \
    adduser -S appuser -u 1001 -G appgroup

# 设置工作目录
WORKDIR /app

# 从构建阶段复制文件
COPY --from=backend-builder /app/backend/target/release/server ./server
COPY --from=frontend-builder /app/frontend/dist ./frontend/dist

# 设置文件权限
RUN chown -R appuser:appgroup /app
RUN chmod +x ./server

# 切换到非root用户
USER appuser

# 暴露端口
EXPOSE 3000

# 健康检查
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD wget --no-verbose --tries=1 --spider http://localhost:3000/api/health || exit 1

# 启动应用
CMD ["./server"]
