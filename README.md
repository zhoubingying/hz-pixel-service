# 汉字点阵提取服务

一个基于Rust开发的点阵提取微服务，支持汉字和英文字符的点阵数据提取，可用于嵌入式显示、LCD驱动等场景。

## 功能特性

- 支持汉字点阵提取
- 支持英文字符点阵提取
- 支持自定义字体大小
- 提供JSON格式和C语言头文件格式两种输出方式
- RESTful API接口
- 支持跨域访问

## 服务启动

服务监听端口通过环境变量 `APP_PORT` 配置，默认端口：`8080`

启动成功后会显示：
```
🚀 汉字点阵提取微服务启动成功！监听：http://0.0.0.0:8080
```

**环境变量配置：**
- `APP_PORT`: 服务监听端口（默认：8080）

## API 接口说明

### 1. 版本检查

**接口地址：** `GET /version`

**功能：** 获取服务版本信息

**请求示例：**
```bash
curl http://127.0.0.1:8080/version
```

**响应示例：**
```json
{
  "service": "HanziPixelExtractorService",
  "version": "1.0.0"
}
```

---

### 2. 汉字点阵提取（JSON格式）

**接口地址：** `GET /ch/extract`

**功能：** 提取指定汉字的点阵数据，返回JSON格式

**请求参数：**
- `chinese_str` (必需): 要提取的汉字字符串
- `font_size` (可选): 字体大小，默认16.0

**请求示例：**
```bash
curl "http://127.0.0.1:8080/ch/extract?chinese_str=汉字是最美的文字&font_size=16"
```

**响应示例：**
```json
{
  "code": 0,
  "service": "HanziPixelExtractorService",
  "chinese_str": "汉字是最美的文字",
  "font_size": 16.0,
  "pixel_str": "点阵数据内容..."
}
```

---

### 3. 汉字点阵提取（C头文件格式）

**接口地址：** `GET /ch/extract/file`

**功能：** 提取指定汉字的点阵数据，返回C语言头文件格式

**请求参数：**
- `chinese_str` (必需): 要提取的汉字字符串
- `font_size` (可选): 字体大小，默认16.0

**请求示例：**
```bash
curl "http://127.0.0.1:8080/ch/extract/file?chinese_str=汉字是最美的文字&font_size=16" -o font_16.h
```

**响应：** 直接下载 `.h` 文件，文件名为 `font_{font_size}.h`

---

### 4. 英文字符点阵提取（JSON格式）

**接口地址：** `GET /en/extract`

**功能：** 提取指定英文字符的点阵数据，返回JSON格式

**请求参数：**
- `english_str` (必需): 要提取的英文字符串
- `font_size` (可选): 字体大小，默认16.0

**请求示例：**
```bash
curl "http://127.0.0.1:8080/en/extract?english_str=ABCD&font_size=16"
```

**响应示例：**
```json
{
  "code": 0,
  "service": "HzPixelExtractorService",
  "english_str": "ABCD",
  "font_size": 16.0,
  "pixel_str": "点阵数据内容..."
}
```

---

### 5. 英文字符点阵提取（C头文件格式）

**接口地址：** `GET /en/extract/file`

**功能：** 提取指定英文字符的点阵数据，返回C语言头文件格式

**请求参数：**
- `english_str` (必需): 要提取的英文字符串
- `font_size` (可选): 字体大小，默认16.0

**请求示例：**
```bash
curl "http://127.0.0.1:8080/en/extract/file?english_str=ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz&font_size=16" -o font_16.h
```

**响应：** 直接下载 `.h` 文件，文件名为 `font_{font_size}.h`

---

### 6. 加法运算（测试接口）

**接口地址：** `GET /add`

**功能：** 执行简单的加法运算（测试用）

**请求参数：**
- `a` (可选): 第一个数字，默认16
- `b` (可选): 第二个数字，默认16

**请求示例：**
```bash
curl "http://127.0.0.1:8080/add?a=16&b=16"
```

**响应示例：**
```json
{
  "service": "EnPixelExtractorService",
  "a": 16,
  "b": 16,
  "value": 32
}
```

## 使用示例

### 示例1：提取汉字点阵

```bash
# 提取"汉字是最美的文字"的点阵数据（JSON格式）
curl "http://127.0.0.1:8080/ch/extract?chinese_str=汉字是最美的文字&font_size=16"

# 提取"汉字是最美的文字"的点阵数据（C头文件格式）
curl "http://127.0.0.1:8080/ch/extract/file?chinese_str=汉字是最美的文字&font_size=16" -o font_16.h
```

### 示例2：提取英文字符点阵

```bash
# 提取所有大小写字母的点阵数据（C头文件格式）
curl "http://127.0.0.1:8080/en/extract/file?english_str=ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz&font_size=16" -o font_16.h

# 提取"ABab"的点阵数据（JSON格式）
curl "http://127.0.0.1:8080/en/extract?english_str=ABab&font_size=16"
```

### 示例3：使用不同字体大小

```bash
# 使用12号字体
curl "http://127.0.0.1:8080/ch/extract?chinese_str=你好&font_size=12"

# 使用24号字体
curl "http://127.0.0.1:8080/ch/extract?chinese_str=你好&font_size=24"
```

## 错误处理

当请求失败时，响应会包含错误信息：

```json
{
  "code": 1,
  "service": "HanziPixelExtractorService",
  "chinese_str": "测试",
  "font_size": 16.0,
  "pixel_str": "Error: 具体错误信息"
}
```

## Docker容器构建

### 使用build-rust.sh构建容器

项目提供了 `build-rust.sh` 脚本用于构建Docker容器镜像。

**构建命令：**
```bash
./build-rust.sh
```

**脚本功能：**
- 使用 `app.Dockerfile` 构建应用镜像
- 生成镜像名称：`harbor.icheer.cn/base/rust-hanzi-pixel-service:ubuntu-24.04`
- 自动推送镜像到Harbor仓库（需取消注释push命令）

**注意事项：**
1. 确保已安装Docker并启动Docker服务
2. 确保有权限访问Harbor镜像仓库
3. 如需修改镜像名称或标签，请编辑 `build-rust.sh` 脚本

**运行容器：**
```bash
docker run -d -p 8080:8080 -e APP_PORT=8080 harbor.icheer.cn/base/rust-hanzi-pixel-service:ubuntu-24.04
```

## 技术栈

- Rust
- Axum (Web框架)
- Tokio (异步运行时)
- Tower-HTTP (CORS支持)
- Moka (缓存)

## 注意事项

1. 服务监听端口通过环境变量 `APP_PORT` 配置，默认端口：`8080`
2. 支持跨域访问（CORS）
3. 字体大小参数支持浮点数
4. 提取的点阵数据可用于嵌入式LCD显示等场景