import React, { useState, useEffect, useCallback } from "react";
import {
  Card,
  Space,
  Typography,
  Select,
  Input,
  Button,
  Divider,
  Popconfirm,
  Tag,
  message,
  Form,
  Modal,
} from "antd";
import {
  ApiOutlined,
  KeyOutlined,
  LinkOutlined,
  PlusOutlined,
  DeleteOutlined,
  ThunderboltOutlined,
  CheckCircleOutlined,
  RobotOutlined,
} from "@ant-design/icons";
import type { LLMProfile } from "../../../types";
import { getLLMConfig, saveLLMConfig, testLLMConnection } from "../../../api/llm";

const { Text } = Typography;

const PROVIDER_OPTIONS = [
  { label: "OpenAI", value: "openai" },
  { label: "Anthropic", value: "anthropic" },
  { label: "火山方舟", value: "doubao" },
  { label: "DeepSeek", value: "deepseek" },
  { label: "自定义", value: "custom" },
];

function genId() {
  return "llm_" + Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
}

const LLMEngineSection: React.FC = () => {
  const [localProfiles, setLocalProfiles] = useState<LLMProfile[]>([]);
  const [activeId, setActiveId] = useState("");
  const [addOpen, setAddOpen] = useState(false);
  const [form] = Form.useForm();
  const [testResult, setTestResult] = useState<string | null>(null);
  const [testLoading, setTestLoading] = useState(false);

  // 从后端加载配置
  useEffect(() => {
    getLLMConfig()
      .then((data) => {
        const profiles = data.config.profiles || [];
        setLocalProfiles(profiles);
        setActiveId(data.config.active_profile_id || "");
      })
      .catch(() => {});
  }, []);

  // 同步配置到后端
  const syncToBackend = useCallback(
    (profiles: LLMProfile[], aid: string) => {
      saveLLMConfig({
        profiles,
        active_profile_id: aid,
        default_model: profiles.find((p) => p.id === aid)?.model || "",
      }).catch(() => {});
    },
    []
  );

  const refresh = (p: LLMProfile[], aid: string) => {
    setLocalProfiles([...p]);
    setActiveId(aid);
    syncToBackend(p, aid);
  };

  const handleAdd = () => {
    const vals = form.getFieldsValue();
    const id = genId();
    const profile: LLMProfile = {
      id,
      name: vals.name || "新配置",
      provider: vals.provider || "custom",
      api_key: vals.api_key || "",
      base_url: vals.base_url || "",
      model: vals.model || "",
      temperature: vals.temperature ?? 0.7,
      max_tokens: vals.max_tokens ?? 8192,
      is_active: localProfiles.length === 0,
    };
    const next = [...localProfiles, profile];
    const aid = profile.is_active ? id : activeId;
    refresh(next, aid);
    setAddOpen(false);
    form.resetFields();
    message.success("配置已添加");
  };

  const handleDelete = (id: string) => {
    const next = localProfiles.filter((p) => p.id !== id);
    const aid = activeId === id && next.length > 0 ? next[0].id : activeId === id ? "" : activeId;
    refresh(next, aid);
    message.success("已删除");
  };

  const handleSetActive = (id: string) => {
    const next = localProfiles.map((p) => ({ ...p, is_active: p.id === id }));
    refresh(next, id);
  };

  const handleTest = async (id: string) => {
    const profile = localProfiles.find((p) => p.id === id);
    if (!profile) return;
    if (!profile.api_key) {
      message.warning("请先填写 API Key");
      return;
    }
    setTestLoading(true);
    setTestResult(null);
    try {
      const { testLLMConnection } = await import("../../../api/llm");
      const res = await testLLMConnection(profile.api_key, profile.base_url, profile.model, "Bonjour");
      setTestResult(res.response || "连接成功");
      message.success("测试请求成功");
    } catch {
      setTestResult("连接失败");
      message.error("测试失败");
    } finally {
      setTestLoading(false);
    }
  };

  return (
    <div>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 16 }}>
        <Text type="secondary" style={{ fontSize: 13 }}>
          管理 LLM 服务配置档案，支持多厂商切换（OpenAI / Anthropic / 火山方舟）
        </Text>
        <Button type="primary" size="small" icon={<PlusOutlined />} onClick={() => setAddOpen(true)}>
          添加配置
        </Button>
      </div>

      {localProfiles.length === 0 ? (
        <Card style={{ textAlign: "center", padding: 40 }}>
          <RobotOutlined style={{ fontSize: 40, color: "#d9d9d9" }} />
          <div style={{ marginTop: 12 }}>
            <Text type="secondary">暂无 LLM 配置，点击上方按钮添加</Text>
          </div>
        </Card>
      ) : (
        localProfiles.map((p) => (
          <Card
            key={p.id}
            size="small"
            style={{ marginBottom: 12 }}
            styles={{ body: { padding: 12 } }}
          >
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
              <Space>
                <Tag color={p.is_active ? "blue" : "default"} style={{ fontSize: 11 }}>
                  {p.is_active ? "活跃" : "待用"}
                </Tag>
                <Text strong>{p.name}</Text>
                <Tag>{p.provider}</Tag>
                <Text type="secondary" style={{ fontSize: 12 }}>
                  {p.model}
                </Text>
              </Space>
              <Space size={4}>
                {!p.is_active && (
                  <Button size="small" type="link" onClick={() => handleSetActive(p.id)}>
                    启用
                  </Button>
                )}
                <Button
                  size="small"
                  type="link"
                  icon={<ThunderboltOutlined />}
                  loading={testLoading}
                  onClick={() => handleTest(p.id)}
                >
                  测试
                </Button>
                <Popconfirm title="确定删除此配置？" onConfirm={() => handleDelete(p.id)}>
                  <Button size="small" type="link" danger icon={<DeleteOutlined />} />
                </Popconfirm>
              </Space>
            </div>
            {testResult && (
              <div
                style={{
                  marginTop: 8,
                  padding: "6px 10px",
                  background: "#f6ffed",
                  borderRadius: 4,
                  fontSize: 12,
                }}
              >
                <CheckCircleOutlined style={{ color: "#52c41a", marginRight: 4 }} />
                {testResult}
              </div>
            )}
          </Card>
        ))
      )}

      {/* 添加配置对话框 */}
      <Modal
        title="添加 LLM 配置"
        open={addOpen}
        onOk={handleAdd}
        onCancel={() => {
          setAddOpen(false);
          form.resetFields();
        }}
        okText="添加"
        cancelText="取消"
      >
        <Form form={form} layout="vertical" style={{ marginTop: 12 }}>
          <Form.Item name="name" label="配置名称" rules={[{ required: true, message: "请输入名称" }]}>
            <Input placeholder="例如：主写作模型" />
          </Form.Item>
          <Form.Item name="provider" label="厂商" initialValue="openai">
            <Select options={PROVIDER_OPTIONS} />
          </Form.Item>
          <Form.Item name="model" label="模型名称" rules={[{ required: true, message: "请输入模型名" }]}>
            <Input placeholder="gpt-4o / claude-sonnet-4-20250514" />
          </Form.Item>
          <Form.Item name="api_key" label="API Key">
            <Input.Password placeholder="sk-..." />
          </Form.Item>
          <Form.Item name="base_url" label="Base URL">
            <Input placeholder="https://api.openai.com/v1" />
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
};

export default LLMEngineSection;