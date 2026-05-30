export interface LLMPreset {
  key: string;
  label: string;
  protocol: string;
  default_model: string;
  default_base_url?: string;
}

export interface LLMProfile {
  id: string;
  name: string;
  provider: string;
  api_key: string;
  base_url: string;
  model: string;
  temperature: number;
  max_tokens: number;
  is_active: boolean;
}

export interface LLMConfig {
  profiles: LLMProfile[];
  active_profile_id: string;
  default_model: string;
}

export interface LLMRuntime {
  provider: string;
  model: string;
  protocol: string;
  using_mock: boolean;
  reason?: string;
}

export interface LLMPanelData {
  config: LLMConfig;
  runtime: LLMRuntime;
}

export const LLM_PRESETS: LLMPreset[] = [
  {
    key: 'openai',
    label: 'OpenAI',
    protocol: 'openai',
    default_model: 'gpt-4o',
    default_base_url: 'https://api.openai.com/v1',
  },
  {
    key: 'deepseek',
    label: 'DeepSeek',
    protocol: 'openai',
    default_model: 'deepseek-v4-pro',
    default_base_url: 'https://api.deepseek.com/v1',
  },
  {
    key: 'anthropic',
    label: 'Anthropic',
    protocol: 'anthropic',
    default_model: 'claude-sonnet-4-20250514',
    default_base_url: 'https://api.anthropic.com',
  },
  {
    key: 'doubao',
    label: '火山方舟',
    protocol: 'openai',
    default_model: 'doubao-seed-2-0-mini-260215',
    default_base_url: 'https://ark.cn-beijing.volces.com/api/v3',
  },
  {
    key: 'custom',
    label: '自定义',
    protocol: 'openai',
    default_model: '',
    default_base_url: '',
  },
];