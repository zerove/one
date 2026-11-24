# Service Mesh 示例 API

示例业务关注服务与工单。

## 健康检查

```http
GET /health
```

返回：

```json
{ "status": "ok" }
```

## 服务

```http
GET /api/services?category=Finance&limit=20&offset=0
POST /api/services
GET /api/services/{service_id}
```

`ServiceItem` 字段：

| 字段 | 说明 |
|---|---|
| `id` | 64 字符以内 |
| `name` | 120 字符以内，不能为空 |
| `category` | 60 字符以内，不能为空 |
| `platforms` | 最多 8 个，不能为空、有重复；条目不能为空且 ≤32 字符 |
| `status` | `healthy` / `degraded` / `down` / `unknown` |
| `latency_ms` | ≤ 600 000 |
| `description` | ≤ 2048 字符 |

`POST /api/services`：

- 新建返回 `201 Created`，并带 `Location: /api/services/{id}`
- 同 `id` 再次注册更新行并返回 `200 OK`
- 校验失败返回统一错误对象

`GET /api/services/{service_id}` 返回单个服务，不存在返回 `404`。

## 工单

```http
GET  /api/tickets?service_id=svc-auth&status=open&limit=20&offset=0
POST /api/tickets
GET  /api/tickets/{ticket_id}
PATCH /api/tickets/{ticket_id}
```

`CreateTicketRequest`：

| 字段 | 限制 |
|---|---|
| `service_id` | 必填，必须存在 |
| `payload` | 必填，1–4096 字符 |

状态流转：

| 当前 | 允许下一状态 |
|---|---|
| `open` | `in_progress`、`closed` |
| `in_progress` | `resolved`、`closed` |
| `resolved` | `closed` |
| `closed` | 终态 |

重复提交当前状态是幂等的；非法流转返回 `409`；不存在返回 `404`。

## 错误

所有错误统一为：

```json
{
  "error": {
    "code": "not_found",
    "message": "service not found: svc-auth"
  }
}
```

常见 `code` 在 [`README.md`](../README.md) 中列出。
