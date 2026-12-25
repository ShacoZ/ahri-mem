# syntax=docker/dockerfile:1

# dsh（deepseek-harness）镜像：从 GitHub 克隆源码 → 装依赖 → 构建 → 运行 Web UI。
# 用于 infra/docker-compose.yml 的 dsh 服务，替换 your-registry/dsh:latest 占位镜像。
#
# 构建：
#   docker build -f infra/dsh.Dockerfile \
#     --build-arg DSH_REPO=https://github.com/deepseek-ai/deepseek-harness.git \
#     --build-arg DSH_REF=master \
#     -t your-registry/dsh:latest .

# ---------- 构建阶段 ----------
FROM node:24-bookworm-slim AS build

# 可复现构建：仓库地址与分支/commit 通过 ARG 传入
ARG DSH_REPO=https://github.com/deepseek-ai/deepseek-harness.git
ARG DSH_REF=master

# node-pty / koffi / esbuild 等 native 依赖需要编译工具链（gcc/g++/make/python3）
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates git build-essential python3 \
    && rm -rf /var/lib/apt/lists/*

# pnpm 版本须与仓库 packageManager 字段一致（pnpm@11.28.5）
RUN npm install -g pnpm@11.28.5

WORKDIR /src
RUN git clone --depth 1 --branch "${DSH_REF}" "${DSH_REPO}" .

# 安装依赖 + 构建产物（README 权威命令：pnpm install && pnpm run build）
# --frozen-lockfile 保证可复现；若 lockfile 与 manifest 不同步导致失败，去掉该参数即可
RUN pnpm install --frozen-lockfile \
    && pnpm run build

# ---------- 运行阶段 ----------
FROM node:24-bookworm-slim AS runtime

# 运行时保留 git（dsh 作为 agent harness 需调用 git），并装回 pnpm 以执行 pnpm dsh web
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates git \
    && rm -rf /var/lib/apt/lists/* \
    && npm install -g pnpm@11.28.5

ENV NODE_ENV=production \
    # 密钥与状态只放 DSH_HOME（禁区 1），绝不下发前端
    DSH_HOME=/dsh-home

WORKDIR /app
# 源码 + node_modules + 构建产物整体带入（dsh 运行时依赖工作区全量）
COPY --from=build /src /app

# Web UI 默认端口（README：http://127.0.0.1:3080）
EXPOSE 3080

CMD ["pnpm", "dsh", "web"]
