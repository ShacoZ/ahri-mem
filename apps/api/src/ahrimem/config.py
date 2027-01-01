"""环境配置：所有配置项均有默认值，可用环境变量覆盖（.env 由启动命令 --env-file 注入）。"""

import os
from pathlib import Path


def _env(name: str, default: str) -> str:
    return os.getenv(name, default)


# 程序根目录（apps/api）
_APP_ROOT = Path(__file__).resolve().parents[2]


# 数据库连接串，按协议自动区分后端：
#   sqlite:///ahrimem.db                SQLite（相对路径按运行目录解析，默认）
#   sqlite:////abs/path/ahrimem.db       SQLite（绝对路径）
#   postgresql://user:pass@host/db       PostgreSQL + pgvector
DATABASE_URL = _env("DATABASE_URL", "sqlite:///ahrimem.db")
# Embedding（fastembed 本地 ONNX 模型）
EMBED_MODEL = _env("EMBED_MODEL", "Qwen/Qwen3-Embedding-0.6B")
EMBED_DIM = int(_env("EMBED_DIM", "1024"))
# 模型权重固定缓存到程序根目录下的 .fastembed，始终允许联网下载
EMBED_CACHE_DIR = str(_APP_ROOT / ".fastembed")
SCENARIO_MATCH_THRESHOLD = float(_env("SCENARIO_MATCH_THRESHOLD", "0.75"))
