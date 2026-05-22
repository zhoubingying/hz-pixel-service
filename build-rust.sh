#!/bin/bash
set -e

# echo "开始构建 rust-builder:rust1.94-ubuntu-24.04 构建镜像"
# docker build --build-arg RUST_VERSION=1.94.0 -f rust/rust-builder.Dockerfile -t harbor.icheer.cn/base/rust-builder:rust1.94-ubuntu-24.04 .
# docker push harbor.icheer.cn/base/rust-builder:rust1.94-ubuntu-24.04

# echo "开始构建 rust-builder:rust1.92-ubuntu-24.04 构建镜像"
# docker build --build-arg RUST_VERSION=1.92.0 -f rust/rust-builder.Dockerfile -t harbor.icheer.cn/base/rust-builder:rust1.92-ubuntu-24.04 .
# docker push harbor.icheer.cn/base/rust-builder:rust1.92-ubuntu-24.04

# echo "开始构建 rust-runtime:ubuntu-24.04 运行镜像"
# docker build -f rust/rust-runtime.Dockerfile -t harbor.icheer.cn/base/rust-runtime:ubuntu-24.04 .
# docker push harbor.icheer.cn/base/rust-runtime:ubuntu-24.04


docker build -f app.Dockerfile -t harbor.icheer.cn/base/rust-hanzi-pixel-service:ubuntu-24.04 .
# docker push harbor.icheer.cn/base/rust-hanzi-pixel-service:ubuntu-24.04
