"""fastembed 本地 embedding 封装：进程内 ONNX 推理 + 异步包装（线程池执行，避免阻塞事件循环）。

模型权重由 fastembed 联网拉取并缓存到程序根目录下的 .fastembed（见 config.EMBED_CACHE_DIR）。
"""

import asyncio
from typing import Sequence

from fastembed import TextEmbedding

from . import config

_model: TextEmbedding | None = None


def _get_model() -> TextEmbedding:
    """惰性创建 fastembed 模型（首次创建时下载/加载权重）。"""
    global _model
    if _model is None:
        model = TextEmbedding(
            model_name=config.EMBED_MODEL,
            cache_dir=config.EMBED_CACHE_DIR,
        )
        if model.embedding_size != config.EMBED_DIM:
            raise ValueError(
                f"EMBED_MODEL={config.EMBED_MODEL} 实际输出 {model.embedding_size} 维，"
                f"与 EMBED_DIM={config.EMBED_DIM} 不一致，请修正后重启"
            )
        _model = model
    return _model


def embed(text: str) -> list[float]:
    """对单条文本做 embedding，返回向量列表（维度 = EMBED_DIM）。"""
    vec = next(iter(_get_model().embed([text])))
    return [float(x) for x in vec]


def embed_many(texts: Sequence[str]) -> list[list[float]]:
    """批量 embedding，返回向量列表的列表。"""
    if not texts:
        return []
    return [[float(x) for x in vec] for vec in _get_model().embed(list(texts))]


async def aembed(text: str) -> list[float]:
    """embed 的异步版本。"""
    return await asyncio.to_thread(embed, text)


async def aembed_many(texts: Sequence[str]) -> list[list[float]]:
    """embed_many 的异步版本。"""
    return await asyncio.to_thread(embed_many, texts)
