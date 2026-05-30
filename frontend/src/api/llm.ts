import api from "./index";
import type { LLMConfig, LLMPanelData, LLMProfile } from "../types";

export async function getLLMConfig(): Promise<LLMPanelData> {
  const res = await api.get("/v1/llm/config");
  return res.data.data;
}

export async function saveLLMConfig(config: LLMConfig): Promise<void> {
  await api.put("/v1/llm/config", config);
}

export async function testLLMConnection(
  apiKey: string,
  baseUrl: string,
  model: string,
  prompt: string
): Promise<{ response: string; model: string; token_usage?: { prompt_tokens: number; completion_tokens: number; total_tokens: number } }> {
  const res = await api.post("/v1/llm/test", {
    api_key: apiKey,
    base_url: baseUrl,
    model,
    prompt,
  });
  return res.data.data;
}