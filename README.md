# 积分商城后端 (Rust + Axum + Kong)

一个基于 Rust/Axum 构建的现代化、高性能积分商城后端项目，通过 Kong API 网关实现统一的认证和流量管理。

## ✨ 项目特点 (Features)

*   🚀 **极致性能**: 基于 Rust 和 Axum 构建，提供纳秒级的响应速度和极低的资源消耗。
*   🛡️ **企业级安全**:
    *   **内存安全**: Rust 从语言层面杜绝了常见的内存安全漏洞。
    *   **网关鉴权**: 使用 Kong API 网关及 JWT 插件，集中处理用户认证，业务代码无感知。
*   🏗️ **现代化架构**: 微服务网关模式，职责分离，高内聚低耦合，易于扩展和维护。

## 🛠️ 技术栈 (Tech Stack)

_项目配套的前端页面[mini_mall_frontend](https://github.com/knysfh/mini_mall_frontend)_

*   **后端框架**: [Rust(1.85.0)](https://www.rust-lang.org/) / [Axum](https://github.com/tokio-rs/axum)
*   **API 网关**: [Kong Gateway](https://konghq.com/kong)
*   **鉴权方案**: [JSON Web Tokens (JWT)](https://jwt.io/)
*   **数据库**: [PostgreSQL](https://www.postgresql.org/)
*   **异步运行时**: [Tokio](https://tokio.rs/)
*   **数据库交互**: [SQLx](https://github.com/launchbadge/sqlx)

## 🚀 快速开始 (Getting Started)

1.  **配置 Kong**: 

_安装 `kong` 之前需要安装 `postgres:17.2` ，若未安装需要运行 `docker pull postgres:17.2` 进行安装_

- 安装Kong

```shell
docker network create kong-net

docker run -d --name kong-database \
 --network=kong-net \
 -p 5432:5432 \
 -e "POSTGRES_USER=kong" \
 -e "POSTGRES_DB=kong" \
 -e "POSTGRES_PASSWORD=kongpass" \
 postgres:17.2

docker run --rm --network=kong-net \
-e "KONG_DATABASE=postgres" \
-e "KONG_PG_HOST=kong-database" \
-e "KONG_PG_PASSWORD=kongpass" \
-e "KONG_PASSWORD=test" \
kong/kong-gateway:3.9.0.0 kong migrations bootstrap

docker run -d --name kong-gateway \
--network=kong-net \
-e "KONG_DATABASE=postgres" \
-e "KONG_PG_HOST=kong-database" \
-e "KONG_PG_USER=kong" \
-e "KONG_PG_PASSWORD=kongpass" \
-e "KONG_PROXY_ACCESS_LOG=/dev/stdout" \
-e "KONG_ADMIN_ACCESS_LOG=/dev/stdout" \
-e "KONG_PROXY_ERROR_LOG=/dev/stderr" \
-e "KONG_ADMIN_ERROR_LOG=/dev/stderr" \
-e "KONG_ADMIN_LISTEN=0.0.0.0:8001" \
-e "KONG_ADMIN_GUI_URL=http://localhost:8002" \
-e KONG_LICENSE_DATA \
-p 8000:8000 \
-p 8443:8443 \
-p 8001:8001 \
-p 8444:8444 \
-p 8002:8002 \
-p 8445:8445 \
-p 8003:8003 \
-p 8004:8004 \
kong/kong-gateway:3.9.0.0
```

程序启动后即可通过[localhost:8002](http://localhost:8002/)打开仪表盘

- 配置Consumers

![KongConsumers](screenshots/kong-consumers.png)

配置Consumers时用到的key对应后端配置文件 `base.yaml` 的 `iss`，secret对应 `jwt_secret`

- 配置服务

![Kong服务](screenshots/kong-service.png)

- 配置路由

![Kong路由](screenshots/kong-routes.png)

- 配置JWT插件

![KongJWT插件](screenshots/kong-jwt.png)

注意JWT插件仅应用在 `protected-api-route` 路由上

2.  **启动后端服务**:

- 初始化数据库

初始化前需要确保已安装 `sqlx`

```shell
./scripts/init_db.sh
```

- 导入数据

_借助数据库工具或脚本导入_

```python
import pandas as pd
from sqlalchemy import create_engine

# 连接数据库
engine = create_engine('postgresql://postgres:password@localhost:5433/mini_mall')

# 读取CSV并导入
df = pd.read_csv('<Your-Path>/data/task_category.csv')
df.to_sql('task_category', engine, if_exists='append', index=False)

# 读取CSV并导入
df = pd.read_csv('<Your-Path>/data/points_task.csv')
df.to_sql('points_task', engine, if_exists='append', index=False)
```

- 运行项目

使用 `cargo run` 运行项目

使用以下脚本测试项目运行状态，正确返回 `access_token` 和 `refresh_token` 表明运行成功

```shell
curl --location 'http://<your-ip>:8000/api/v1/auth/register' \
--header 'Content-Type: application/json' \
--data-raw '{
    "username": "admin",
    "password": "adminTEST2@",
    "platform": "Web",
    "deviceName": "macos 18.0"
}'
```

## 📖 项目参考 (Acknowledgements)

- [zero-to-production](https://github.com/LukeMathWalker/zero-to-production)

- [Flutter-Actix-App](https://github.com/thomassimmer/Flutter-Actix-App)
