-- Add migration script here
CREATE TYPE risk_level_enum AS ENUM ('low', 'medium', 'high');

CREATE TYPE login_status_enum AS ENUM ('success', 'failed');

CREATE TYPE login_type_enum AS ENUM ('password', 'token', '2fa');

CREATE TYPE order_status_enum AS ENUM ('pending', 'completed', 'cancelled');

CREATE TYPE points_status_enum AS ENUM ('valid', 'expired', 'used');

-- 用户基础信息表
CREATE TABLE user_basic_info (
    id UUID PRIMARY KEY,
    username VARCHAR(255) NOT NULL UNIQUE,
    password VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    -- 记录操作人
    deleted_at TIMESTAMPTZ -- 软删除
);

CREATE INDEX idx_user_basic_info_username ON user_basic_info (username);

-- 用户令牌表
CREATE TABLE user_token (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES user_basic_info(id) ON DELETE CASCADE,
    platform VARCHAR(50) NOT NULL,
    session_jti UUID NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ,
    UNIQUE (user_id, platform)
);

CREATE INDEX idx_user_token_user_platform ON user_token (user_id, platform);

-- 用户登录历史表（按时间分区）
CREATE TABLE user_login_history (
    id UUID NOT NULL,
    user_id UUID NOT NULL REFERENCES user_basic_info(id) ON DELETE CASCADE,
    ip_address VARCHAR(45) NOT NULL,
    geo_location VARCHAR(255),
    platform VARCHAR(50) NOT NULL,
    device_info VARCHAR(255) NOT NULL,
    login_time TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    login_status login_status_enum NOT NULL,
    login_type login_type_enum NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ,
    PRIMARY KEY (id, login_time) -- 主键必须包含分区键
) PARTITION BY RANGE (login_time);

CREATE INDEX idx_user_login_history_user_id ON user_login_history (user_id);

CREATE INDEX idx_user_login_history_login_time ON user_login_history (login_time);

-- 示例分区
CREATE TABLE user_login_history_2025 PARTITION OF user_login_history FOR
VALUES
FROM
    ('2025-01-01') TO ('2026-01-01');

-- 用户风险信息表
CREATE TABLE user_risk_info (
    id UUID PRIMARY KEY REFERENCES user_basic_info(id) ON DELETE CASCADE,
    risk_level risk_level_enum NOT NULL DEFAULT 'low',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

-- 任务类别表
CREATE TABLE task_category (
    id UUID PRIMARY KEY,
    category_name VARCHAR(255) NOT NULL UNIQUE,
    description TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

-- 积分任务表
CREATE TABLE points_task (
    id UUID PRIMARY KEY,
    task_name VARCHAR(255) NOT NULL,
    description TEXT NOT NULL,
    category_id UUID NOT NULL REFERENCES task_category(id),
    platform_logo_url VARCHAR(2083) NOT NULL,
    points_reward BIGINT NOT NULL CHECK (points_reward >= 0),
    available_stock INT NOT NULL CHECK (available_stock >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ,
    expiration_time TIMESTAMPTZ
);

CREATE INDEX idx_points_task_category_id ON points_task (category_id);

-- 用户任务状态表（使用复合主键）
CREATE TABLE user_task_status (
    user_id UUID NOT NULL REFERENCES user_basic_info(id) ON DELETE CASCADE,
    task_id UUID NOT NULL REFERENCES points_task(id) ON DELETE CASCADE,
    completed BOOLEAN NOT NULL DEFAULT FALSE,
    completion_time TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ,
    PRIMARY KEY (user_id, task_id)
);

-- 用户积分余额表（用于快速查询积分）
CREATE TABLE user_points_balance (
    user_id UUID PRIMARY KEY REFERENCES user_basic_info(id) ON DELETE CASCADE,
    total_points BIGINT NOT NULL DEFAULT 0 CHECK (total_points >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

-- 积分变动类型表
CREATE TABLE points_change_type (
    id SERIAL PRIMARY KEY,
    type_name VARCHAR(50) NOT NULL UNIQUE,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

-- 初始化积分变动类型
INSERT INTO
    points_change_type (type_name, description)
VALUES
    ('task_completion', '完成任务获得积分'),
    ('points_consumption', '消费积分'),
    ('points_expiration', '积分过期'),
    ('points_refund', '积分退回');

-- 商品类别表
CREATE TABLE item_category (
    id UUID PRIMARY KEY,
    category_name VARCHAR(255) NOT NULL UNIQUE,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

-- 积分商城商品表
CREATE TABLE points_store_items (
    id UUID PRIMARY KEY,
    item_name VARCHAR(255) NOT NULL,
    description TEXT,
    category_id UUID REFERENCES item_category(id),
    image_url VARCHAR(2083),
    points_cost BIGINT NOT NULL CHECK (points_cost >= 0),
    available_stock INT NOT NULL CHECK (available_stock >= 0),
    version INT NOT NULL DEFAULT 1,
    -- 版本控制
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

CREATE INDEX idx_points_store_items_category_id ON points_store_items (category_id);

-- 积分商城订单表
CREATE TABLE points_store_orders (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES user_basic_info(id) ON DELETE CASCADE,
    total_points_cost BIGINT NOT NULL CHECK (total_points_cost >= 0),
    order_status order_status_enum NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

CREATE INDEX idx_points_store_orders_user_id ON points_store_orders (user_id);

-- 积分商城订单明细表
CREATE TABLE points_store_order_items (
    id SERIAL PRIMARY KEY,
    order_id UUID NOT NULL REFERENCES points_store_orders(id) ON DELETE CASCADE,
    item_id UUID NOT NULL REFERENCES points_store_items(id),
    quantity INT NOT NULL CHECK (quantity > 0),
    points_cost_per_item BIGINT NOT NULL CHECK (points_cost_per_item >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

CREATE INDEX idx_points_store_order_items_item_id ON points_store_order_items (item_id);

-- 商品评价表
CREATE TABLE item_reviews (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES user_basic_info(id) ON DELETE CASCADE,
    item_id UUID NOT NULL REFERENCES points_store_items(id) ON DELETE CASCADE,
    rating INT NOT NULL CHECK (
        rating >= 1
        AND rating <= 5
    ),
    comment TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

CREATE INDEX idx_item_reviews_item_id ON item_reviews (item_id);

CREATE TABLE user_points_log (
    id SERIAL NOT NULL,
    user_id UUID NOT NULL REFERENCES user_basic_info(id) ON DELETE CASCADE,
    points_change_type_id INT NOT NULL REFERENCES points_change_type(id),
    points BIGINT NOT NULL,
    reference_id UUID,
    -- 任务ID或订单ID
    issued_time TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expiration_time TIMESTAMPTZ,
    status points_status_enum NOT NULL DEFAULT 'valid',
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by UUID,
    deleted_at TIMESTAMPTZ,
    PRIMARY KEY (id, issued_time) -- 主键必须包含分区键
) PARTITION BY RANGE (issued_time);

CREATE INDEX idx_user_points_log_user_id ON user_points_log (user_id);

CREATE INDEX idx_user_points_log_issued_time ON user_points_log (issued_time);

-- 示例分区
CREATE TABLE user_points_log_2025 PARTITION OF user_points_log FOR
VALUES
FROM
    ('2025-01-01') TO ('2026-01-01');

-- 物化视图：用户积分排行榜
CREATE MATERIALIZED VIEW user_points_ranking AS
SELECT
    u.id,
    u.username,
    upb.total_points,
    RANK() OVER (
        ORDER BY
            upb.total_points DESC
    ) as rank
FROM
    user_basic_info u
    JOIN user_points_balance upb ON u.id = upb.user_id
WHERE
    u.deleted_at IS NULL WITH DATA;

CREATE INDEX idx_user_points_ranking_total_points ON user_points_ranking (total_points);