# ==========================================
# 第一阶段：编译构建 (Build Stage)
# 作用：Rust 项目编译，生成 release 二进制文件
# ==========================================
FROM harbor.icheer.cn/base/rust-builder:rust1.94-ubuntu-24.04 AS builder

# 构建环境变量（基础镜像自动注入）
# ${BUILD_HOME}  : 构建工作目录
# ${BUILD_USER}  : 隔离构建用户
# ${BUILD_GROUP} : 构建用户组
# ${BUILD_UID}   : 构建用户 UID
# ${BUILD_GID}   : 构建用户组 GID

# ==========================================
# Step 1：先复制依赖配置文件，利用 Docker 缓存加速构建
# 只有 Cargo.toml/Cargo.lock 变化时，才重新下载依赖
# ==========================================
COPY --chown=${BUILD_USER}:${BUILD_GROUP} Cargo.toml Cargo.lock ./

# 创建临时 main.rs，让 cargo 提前下载并缓存所有依赖
RUN mkdir -p src && echo "fn main() {}" > src/main.rs
RUN --mount=type=cache,target=${BUILD_HOME}/.cargo/registry,uid=${BUILD_UID},gid=${BUILD_GID} \
    cargo build --release --bin hanzi-pixel-service

# ==========================================
# Step 2：复制真实项目源码
# ==========================================
COPY --chown=${BUILD_USER}:${BUILD_GROUP} . .

# 确保文件更新，触发真实代码编译
RUN touch src/main.rs

# ==========================================
# Step 3：正式编译 Rust 二进制文件
# ==========================================
RUN --mount=type=cache,target=${BUILD_HOME}/.cargo/registry,uid=${BUILD_UID},gid=${BUILD_GID} \
    cargo build --release --bin hanzi-pixel-service

# ==========================================
# 第二阶段：生产运行 (Runtime Stage)
# 作用：最小化运行环境，只放二进制 + 资源文件
# ==========================================
FROM harbor.icheer.cn/base/rust-runtime:ubuntu-24.04 AS runtime

# 运行时环境变量（基础镜像自动注入）
# ${APP_HOME}     : 应用运行根目录
# ${APP_USER}     : 低权限运行用户
# ${APP_GROUP}    : 运行用户组
# ${LOGGING_PATH} : 日志目录

# 业务环境变量（运行时自动注入）
# ${ENV_ID}        : 环境标识(dev/test/prod)
# ${APP_PORT}      : 服务端口
# ${APP_MGMT_PORT} : 监控端口
# ${APP_GRPC_PORT} : gRPC端口

# ==========================================
# Step 4：复制编译产物（二进制文件）
# ==========================================
COPY --chown=${APP_USER}:${APP_GROUP} --from=builder ${BUILD_HOME}/target/release/hanzi-pixel-service ${APP_HOME}/rustapp

USER root
RUN mkdir -p /usr/share/fonts/truetype/droid
RUN mkdir -p /usr/share/fonts/truetype/liberation

COPY DroidSansFallbackFull.ttf /usr/share/fonts/truetype/droid/
COPY LiberationSansNarrow-Regular.ttf /usr/share/fonts/truetype/liberation/

USER ${APP_USER}

# RUN mkdir -p /usr/share/fonts/truetype/droid
# COPY --chown=root:root DroidSansFallbackFull.ttf /usr/share/fonts/truetype/droid/
# COPY --chown=root:root LiberationSansNarrow-Regular.ttf /usr/share/fonts/truetype/liberation/

# ==========================================
# Step 5：启动程序
# 生产最佳实践：直接运行二进制
# 配置读取方式：推荐在 Rust 代码内部使用上述环境变量。这里示例提供了长参数的形式，应用根据情况进行选择。
# ==========================================
ENTRYPOINT ["/bin/sh", "-c", "exec ./rustapp --port ${APP_PORT} --mgmt-port ${APP_MGMT_PORT} --env-id ${ENV_ID} --logging-path=\"${LOGGING_PATH}\""]