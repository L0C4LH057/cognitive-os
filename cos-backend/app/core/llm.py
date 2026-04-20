"""
COS — Multi-Provider LLM Abstraction
Supports: Anthropic Claude, Google Gemini, DeepSeek, Moonshot, OpenAI
Auto-detects available providers from API keys.
Falls back through providers if one fails.

Usage:
    from app.core.llm import llm
    response = await llm.complete("system prompt", "user message")
    async for chunk in llm.stream("system prompt", "user message"):
        print(chunk, end="")
"""

import json
import asyncio
from typing import AsyncIterator, List, Dict, Optional, Any
from dataclasses import dataclass
from enum import Enum


class LLMProvider(str, Enum):
    ANTHROPIC = "anthropic"
    GEMINI = "gemini"
    DEEPSEEK = "deepseek"
    MOONSHOT = "moonshot"
    OPENAI = "openai"


@dataclass
class LLMConfig:
    provider: LLMProvider
    api_key: str
    model: str
    max_tokens: int = 4096
    temperature: float = 0.3


# ─────────────────────────────────────────────
# PROVIDER IMPLEMENTATIONS
# ─────────────────────────────────────────────

async def _anthropic_complete(config: LLMConfig, system: str, messages: List[Dict], max_tokens: int = None) -> str:
    import anthropic
    client = anthropic.AsyncAnthropic(api_key=config.api_key)
    resp = await client.messages.create(
        model=config.model,
        max_tokens=max_tokens or config.max_tokens,
        system=system,
        messages=messages,
    )
    return resp.content[0].text


async def _anthropic_stream(config: LLMConfig, system: str, messages: List[Dict], max_tokens: int = None) -> AsyncIterator[str]:
    import anthropic
    client = anthropic.AsyncAnthropic(api_key=config.api_key)
    async with client.messages.stream(
        model=config.model,
        max_tokens=max_tokens or config.max_tokens,
        system=system,
        messages=messages,
    ) as stream:
        async for text in stream.text_stream:
            yield text


async def _gemini_complete(config: LLMConfig, system: str, messages: List[Dict], max_tokens: int = None) -> str:
    from google import genai
    client = genai.Client(api_key=config.api_key)
    # Build combined content: system + messages
    contents = []
    if system:
        contents.append({"role": "user", "parts": [{"text": f"[System Instructions]\n{system}"}]})
        contents.append({"role": "model", "parts": [{"text": "Understood. I will follow these instructions."}]})
    for msg in messages:
        role = "user" if msg["role"] == "user" else "model"
        contents.append({"role": role, "parts": [{"text": msg["content"]}]})

    response = await asyncio.to_thread(
        lambda: client.models.generate_content(
            model=config.model,
            contents=contents,
            config={"max_output_tokens": max_tokens or config.max_tokens, "temperature": config.temperature},
        )
    )
    return response.text


async def _gemini_stream(config: LLMConfig, system: str, messages: List[Dict], max_tokens: int = None) -> AsyncIterator[str]:
    from google import genai
    client = genai.Client(api_key=config.api_key)
    contents = []
    if system:
        contents.append({"role": "user", "parts": [{"text": f"[System Instructions]\n{system}"}]})
        contents.append({"role": "model", "parts": [{"text": "Understood. I will follow these instructions."}]})
    for msg in messages:
        role = "user" if msg["role"] == "user" else "model"
        contents.append({"role": role, "parts": [{"text": msg["content"]}]})

    # Gemini streaming via thread
    def _gen():
        return client.models.generate_content_stream(
            model=config.model,
            contents=contents,
            config={"max_output_tokens": max_tokens or config.max_tokens, "temperature": config.temperature},
        )

    stream = await asyncio.to_thread(_gen)
    for chunk in stream:
        if chunk.text:
            yield chunk.text


async def _openai_compat_complete(config: LLMConfig, system: str, messages: List[Dict], max_tokens: int = None, base_url: str = None) -> str:
    """OpenAI-compatible API (works for DeepSeek, Moonshot, OpenAI)."""
    import openai
    client = openai.AsyncOpenAI(api_key=config.api_key, base_url=base_url)
    api_messages = []
    if system:
        api_messages.append({"role": "system", "content": system})
    api_messages.extend(messages)

    resp = await client.chat.completions.create(
        model=config.model,
        messages=api_messages,
        max_tokens=max_tokens or config.max_tokens,
        temperature=config.temperature,
    )
    return resp.choices[0].message.content


async def _openai_compat_stream(config: LLMConfig, system: str, messages: List[Dict], max_tokens: int = None, base_url: str = None) -> AsyncIterator[str]:
    """OpenAI-compatible streaming API."""
    import openai
    client = openai.AsyncOpenAI(api_key=config.api_key, base_url=base_url)
    api_messages = []
    if system:
        api_messages.append({"role": "system", "content": system})
    api_messages.extend(messages)

    stream = await client.chat.completions.create(
        model=config.model,
        messages=api_messages,
        max_tokens=max_tokens or config.max_tokens,
        temperature=config.temperature,
        stream=True,
    )
    async for chunk in stream:
        delta = chunk.choices[0].delta
        if delta.content:
            yield delta.content


# Base URLs for OpenAI-compatible providers
PROVIDER_BASE_URLS = {
    LLMProvider.DEEPSEEK: "https://api.deepseek.com",
    LLMProvider.MOONSHOT: "https://api.moonshot.cn/v1",
    LLMProvider.OPENAI: None,  # uses default
}


# ─────────────────────────────────────────────
# LLM ROUTER
# ─────────────────────────────────────────────

class LLMRouter:
    """
    Auto-discovers available LLM providers and routes requests.
    Tries providers in priority order, falls back if one fails.
    """

    def __init__(self):
        self._configs: List[LLMConfig] = []
        self._initialized = False

    def initialize(self, settings):
        """Called at app startup with settings."""
        if self._initialized:
            return

        # Priority order: Anthropic > Gemini > DeepSeek > Moonshot > OpenAI
        provider_map = [
            (LLMProvider.ANTHROPIC, settings.ANTHROPIC_API_KEY, settings.ANTHROPIC_MODEL),
            (LLMProvider.GEMINI, settings.GEMINI_API_KEY, settings.GEMINI_MODEL),
            (LLMProvider.DEEPSEEK, settings.DEEPSEEK_API_KEY, settings.DEEPSEEK_MODEL),
            (LLMProvider.MOONSHOT, settings.MOONSHOT_API_KEY, settings.MOONSHOT_MODEL),
            (LLMProvider.OPENAI, settings.OPENAI_API_KEY, settings.OPENAI_MODEL),
        ]

        for provider, key, model in provider_map:
            if key:
                self._configs.append(LLMConfig(
                    provider=provider,
                    api_key=key,
                    model=model,
                    max_tokens=settings.LLM_MAX_TOKENS,
                    temperature=settings.LLM_TEMPERATURE,
                ))

        self._initialized = True
        if self._configs:
            print(f"  LLM providers active: {[c.provider.value for c in self._configs]}")
        else:
            print("  ⚠ No LLM API keys configured. Using zero-LLM mode.")

    @property
    def available(self) -> bool:
        return len(self._configs) > 0

    @property
    def primary(self) -> Optional[LLMConfig]:
        return self._configs[0] if self._configs else None

    @property
    def providers(self) -> List[str]:
        return [c.provider.value for c in self._configs]

    async def complete(
        self,
        system: str,
        user_message: str,
        max_tokens: int = None,
        history: List[Dict] = None,
    ) -> str:
        """
        Send a completion request. Tries providers in order.
        Returns the response text.
        """
        if not self._configs:
            return "[No LLM provider configured. Set an API key in .env]"

        messages = list(history or [])
        messages.append({"role": "user", "content": user_message})

        last_error = None
        for config in self._configs:
            try:
                return await self._complete_with(config, system, messages, max_tokens)
            except Exception as e:
                last_error = e
                print(f"  LLM {config.provider.value} failed: {e}")
                continue

        return f"[All LLM providers failed. Last error: {last_error}]"

    async def stream(
        self,
        system: str,
        user_message: str,
        max_tokens: int = None,
        history: List[Dict] = None,
    ) -> AsyncIterator[str]:
        """
        Stream a response. Tries providers in order.
        """
        if not self._configs:
            yield "[No LLM provider configured. Set an API key in .env]"
            return

        messages = list(history or [])
        messages.append({"role": "user", "content": user_message})

        for config in self._configs:
            try:
                async for chunk in self._stream_with(config, system, messages, max_tokens):
                    yield chunk
                return  # success — stop trying
            except Exception as e:
                print(f"  LLM {config.provider.value} stream failed: {e}")
                continue

        yield "[All LLM providers failed]"

    async def complete_json(
        self,
        system: str,
        user_message: str,
        max_tokens: int = None,
    ) -> Any:
        """Complete and parse JSON response."""
        import re
        raw = await self.complete(system, user_message, max_tokens)
        # Strip markdown fences
        raw = re.sub(r"```(?:json)?", "", raw).strip()
        try:
            return json.loads(raw)
        except json.JSONDecodeError:
            return None

    # ── Internal dispatch ──

    async def _complete_with(self, config: LLMConfig, system: str, messages: List[Dict], max_tokens: int = None) -> str:
        if config.provider == LLMProvider.ANTHROPIC:
            return await _anthropic_complete(config, system, messages, max_tokens)
        elif config.provider == LLMProvider.GEMINI:
            return await _gemini_complete(config, system, messages, max_tokens)
        else:
            base_url = PROVIDER_BASE_URLS.get(config.provider)
            return await _openai_compat_complete(config, system, messages, max_tokens, base_url)

    async def _stream_with(self, config: LLMConfig, system: str, messages: List[Dict], max_tokens: int = None) -> AsyncIterator[str]:
        if config.provider == LLMProvider.ANTHROPIC:
            async for chunk in _anthropic_stream(config, system, messages, max_tokens):
                yield chunk
        elif config.provider == LLMProvider.GEMINI:
            async for chunk in _gemini_stream(config, system, messages, max_tokens):
                yield chunk
        else:
            base_url = PROVIDER_BASE_URLS.get(config.provider)
            async for chunk in _openai_compat_stream(config, system, messages, max_tokens, base_url):
                yield chunk


# Singleton instance — import and use everywhere
llm = LLMRouter()
