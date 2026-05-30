# ============================================
# PenGen 后端 Dockerfile (Render 部署)
# 多阶段构建：编译 + 运行
# ============================================

# --- 阶段 1: 编译 ---
FROM rust:1.75 AS builder

WORKDIR /app

# 安装 Rust 依赖在构建期需要的系统包（lance-encoding 依赖 protoc）
RUN apt-get update && apt-get install -y \
    ca-certificates \
    protobuf-compiler \
    && rm -rf /var/lib/apt/lists/*

# 先复制 Cargo 文件，利用 Docker 缓存层
COPY Cargo.toml Cargo.lock ./
COPY pengen-domain/Cargo.toml ./pengen-domain/
COPY pengen-application/Cargo.toml ./pengen-application/
COPY pengen-infrastructure/Cargo.toml ./pengen-infrastructure/
COPY pengen-server/Cargo.toml ./pengen-server/

# 创建空的 src 目录让 cargo 能解析依赖
RUN mkdir -p pengen-domain/src && echo "pub mod lib;" > pengen-domain/src/lib.rs
RUN mkdir -p pengen-application/src && for f in autopilot citation knowledge outline project quality writing; do mkdir -p pengen-application/src/$f && echo "pub mod $f;" > pengen-application/src/$f/mod.rs; done && echo "pub mod autopilot; pub mod citation; pub mod knowledge; pub mod outline; pub mod project; pub mod quality; pub mod writing; pub mod lib;" > pengen-application/src/lib.rs
RUN mkdir -p pengen-infrastructure/src && for f in chunker citation_formatter llm parser persistence vector_db vector parsers; do mkdir -p pengen-infrastructure/src/$f && echo "pub mod $f;" > pengen-infrastructure/src/$f/mod.rs; done && echo "pub mod chunker; pub mod citation_formatter; pub mod llm; pub mod parser; pub mod persistence; pub mod vector; pub mod vector_db; pub mod parsers; pub mod lib;" > pengen-infrastructure/src/lib.rs
RUN mkdir -p pengen-server/src && touch pengen-server/src/main.rs pengen-server/src/lib.rs

# 编译依赖（缓存层，不因代码变更而重新编译）
RUN cargo build --release -p pengen-server || true

# 复制真实源码并编译
COPY . .
RUN rm -rf target/release/deps/pengen_server-*
RUN touch -r Cargo.toml Cargo.lock
RUN cargo build --release -p pengen-server

# --- 阶段 2: 运行 ---
FROM debian:bookworm-slim

# 安装运行时依赖（SQLite 等）
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# 从编译阶段复制二进制文件
COPY --from=builder /app/target/release/pengen-server .

# 创建数据目录
RUN mkdir -p data logs

# Render 要求使用 PORT 环境变量
ENV PORT=8006
ENV RUST_LOG=info

EXPOSE 8006

CMD ["./pengen-server"]
