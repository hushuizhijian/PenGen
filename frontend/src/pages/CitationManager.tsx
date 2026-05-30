import React, { useEffect, useState, useMemo } from "react";
import { useParams, useNavigate } from "react-router-dom";
import {
  Typography,
  Table,
  Card,
  Select,
  Space,
  Button,
  Tag,
  Tooltip,
  message,
  Row,
  Col,
} from "antd";
import {
  CopyOutlined,
  ExportOutlined,
  LinkOutlined,
  ArrowLeftOutlined,
  ReloadOutlined,
} from "@ant-design/icons";
import type { ColumnsType } from "antd/es/table";
import * as citationApi from "../api/citation";
import type { CitationItem } from "../api/citation";

const { Title, Text } = Typography;

interface CitationRow extends CitationItem {
  key: string;
}

const CITATION_STYLES: Record<string, { label: string; ex: string }> = {
  gb7714: {
    label: "GB/T 7714（国标）",
    ex: "张三, 李四. 论文标题[J]. 期刊名, 2024, 40(2): 100-110.",
  },
  apa: {
    label: "APA 7th",
    ex: "Zhang, S., & Li, S. (2024). Paper title. Journal Name, 40(2), 100-110.",
  },
  mla: {
    label: "MLA 9th",
    ex: 'Zhang, San, and Si Li. "Paper Title." Journal Name, vol. 40, no. 2, 2024, pp. 100-110.',
  },
};

const CitationManager: React.FC = () => {
  const { projectId } = useParams<{ projectId: string }>();
  const navigate = useNavigate();

  const [citations, setCitations] = useState<CitationRow[]>([]);
  const [loading, setLoading] = useState(false);
  const [style, setStyle] = useState<string>("gb7714");
  const [previewId, setPreviewId] = useState<string | null>(null);

  const loadCitations = async () => {
    if (!projectId) return;
    setLoading(true);
    try {
      const data = await citationApi.getCitations(projectId);
      setCitations(data.map((c) => ({ ...c, key: c.id })));
    } catch {
      message.error("加载引用列表失败");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadCitations();
  }, [projectId]);

  const handleStyleChange = async (newStyle: string) => {
    if (!projectId) return;
    setStyle(newStyle);
    try {
      await citationApi.updateCitationStyle(projectId, newStyle);
      message.success(`引用格式已切换为 ${CITATION_STYLES[newStyle]?.label}`);
      // 重新加载以获取新格式的引用
      loadCitations();
    } catch {
      message.warning("格式切换请求已发送，后端可能尚未支持热切换");
    }
  };

  const handleCopy = (text: string) => {
    navigator.clipboard.writeText(text).then(() => message.success("已复制到剪贴板"));
  };

  const columns: ColumnsType<CitationRow> = [
    {
      title: "#",
      dataIndex: "index",
      key: "index",
      width: 50,
      render: (_: unknown, __: CitationRow, i: number) => (
        <Text type="secondary" style={{ fontSize: 12 }}>
          [{i + 1}]
        </Text>
      ),
    },
    {
      title: "引用文本",
      dataIndex: "formatted_text",
      key: "formatted_text",
      ellipsis: true,
      render: (text: string, record: CitationRow) => (
        <Tooltip title={text} placement="topLeft">
          <Text
            style={{
              fontSize: 13,
              fontFamily: '"Times New Roman", serif',
              cursor: "pointer",
            }}
            onClick={() => setPreviewId(previewId === record.id ? null : record.id)}
          >
            {text}
          </Text>
        </Tooltip>
      ),
    },
    {
      title: "来源",
      dataIndex: "source_file",
      key: "source_file",
      width: 160,
      ellipsis: true,
      render: (v: string) => (
        <Text type="secondary" style={{ fontSize: 12 }}>
          {v}
        </Text>
      ),
    },
    {
      title: "年份",
      dataIndex: "year",
      key: "year",
      width: 60,
      render: (v: number) => (
        <Tag color="blue" style={{ fontSize: 11 }}>
          {v}
        </Tag>
      ),
    },
    {
      title: "类型",
      dataIndex: "journal",
      key: "type",
      width: 80,
      render: (v: string | undefined) =>
        v ? <Tag style={{ fontSize: 10 }}>期刊</Tag> : <Tag style={{ fontSize: 10 }}>其他</Tag>,
    },
    {
      title: "操作",
      key: "actions",
      width: 80,
      render: (_: unknown, record: CitationRow) => (
        <Space size={2}>
          <Tooltip title="复制引用">
            <Button
              size="small"
              type="text"
              icon={<CopyOutlined />}
              onClick={() => handleCopy(record.formatted_text)}
            />
          </Tooltip>
          <Tooltip title="查看来源">
            <Button size="small" type="text" icon={<LinkOutlined />} />
          </Tooltip>
        </Space>
      ),
    },
  ];

  const activeStyle = CITATION_STYLES[style] || CITATION_STYLES.gb7714;

  return (
    <div>
      {/* 顶部 */}
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 24 }}>
        <Space>
          <Button
            icon={<ArrowLeftOutlined />}
            onClick={() => navigate(`/projects/${projectId}`)}
            type="text"
          >
            返回工作台
          </Button>
          <Title level={4} style={{ margin: 0 }}>
            引用管理
          </Title>
          <Tag>{citations.length} 条引用</Tag>
        </Space>
        <Space>
          <Text type="secondary" style={{ fontSize: 13 }}>
            引用格式：
          </Text>
          <Select
            value={style}
            onChange={handleStyleChange}
            style={{ width: 200 }}
            options={Object.entries(CITATION_STYLES).map(([k, v]) => ({
              value: k,
              label: v.label,
            }))}
          />
          <Button icon={<ReloadOutlined />} onClick={loadCitations}>
            刷新
          </Button>
        </Space>
      </div>

      <Row gutter={24}>
        {/* 引用列表 */}
        <Col xs={24} lg={previewId ? 14 : 24}>
          <Card>
            <Table
              columns={columns}
              dataSource={citations}
              loading={loading}
              size="middle"
              pagination={{ pageSize: 10, showSizeChanger: true }}
              locale={{ emptyText: "该项目暂无引用记录" }}
            />
          </Card>
        </Col>

        {/* 预览面板 */}
        {previewId && (
          <Col xs={24} lg={10}>
            <Card
              title="引用详情"
              extra={
                <Button
                  size="small"
                  type="text"
                  onClick={() => setPreviewId(null)}
                >
                  关闭
                </Button>
              }
            >
              {(() => {
                const cit = citations.find((c) => c.id === previewId);
                if (!cit) return null;

                return (
                  <div>
                    <div
                      style={{
                        padding: 16,
                        background: "#f6ffed",
                        borderRadius: 8,
                        marginBottom: 16,
                        border: "1px solid #b7eb8f",
                      }}
                    >
                      <Text
                        style={{
                          fontSize: 14,
                          fontFamily: '"Times New Roman", serif',
                          lineHeight: 1.8,
                        }}
                      >
                        {cit.formatted_text}
                      </Text>
                    </div>

                    <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 12 }}>
                      <div>
                        <Text type="secondary" style={{ fontSize: 11 }}>
                          作者
                        </Text>
                        <div>
                          <Text strong style={{ fontSize: 13 }}>
                            {cit.authors}
                          </Text>
                        </div>
                      </div>
                      <div>
                        <Text type="secondary" style={{ fontSize: 11 }}>
                          年份
                        </Text>
                        <div>
                          <Tag color="blue">{cit.year}</Tag>
                        </div>
                      </div>
                      <div style={{ gridColumn: "1 / -1" }}>
                        <Text type="secondary" style={{ fontSize: 11 }}>
                          标题
                        </Text>
                        <div>
                          <Text style={{ fontSize: 13 }}>{cit.title}</Text>
                        </div>
                      </div>
                      {cit.journal && (
                        <div>
                          <Text type="secondary" style={{ fontSize: 11 }}>
                            期刊
                          </Text>
                          <div>
                            <Text style={{ fontSize: 13 }}>{cit.journal}</Text>
                          </div>
                        </div>
                      )}
                      {cit.doi && (
                        <div>
                          <Text type="secondary" style={{ fontSize: 11 }}>
                            DOI
                          </Text>
                          <div>
                            <Text style={{ fontSize: 12 }} copyable>
                              {cit.doi}
                            </Text>
                          </div>
                        </div>
                      )}
                      <div>
                        <Text type="secondary" style={{ fontSize: 11 }}>
                          使用次数
                        </Text>
                        <div>
                          <Tag color="purple">{cit.usage_count}</Tag>
                        </div>
                      </div>
                      <div>
                        <Text type="secondary" style={{ fontSize: 11 }}>
                          来源文件
                        </Text>
                        <div>
                          <Text style={{ fontSize: 12 }}>{cit.source_file}</Text>
                        </div>
                      </div>
                    </div>

                    <Button
                      icon={<CopyOutlined />}
                      onClick={() => handleCopy(cit.formatted_text)}
                      style={{ marginTop: 16 }}
                      block
                    >
                      复制引用文本
                    </Button>
                  </div>
                );
              })()}
            </Card>
          </Col>
        )}
      </Row>
    </div>
  );
};

export default CitationManager;