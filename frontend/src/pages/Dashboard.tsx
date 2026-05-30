import React, { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import {
  Card,
  Button,
  Input,
  InputNumber,
  Modal,
  Form,
  Select,
  Space,
  Tag,
  Popconfirm,
  Typography,
  Row,
  Col,
  message,
} from "antd";
import {
  PlusOutlined,
  EditOutlined,
  SearchOutlined,
  DeleteOutlined,
  FileTextOutlined,
  ThunderboltOutlined,
} from "@ant-design/icons";
import { useProjectStore } from "../stores/useProjectStore";
import { LoadingSpinner } from "../components/common";
import dayjs from "dayjs";

const { Title, Text, Paragraph } = Typography;

const DISCIPLINES = [
  "计算机科学",
  "生物学",
  "医学",
  "物理学",
  "化学",
  "数学",
  "经济学",
  "管理学",
  "社会学",
  "心理学",
  "教育学",
  "教育管理学",
  "其他",
];

const Dashboard: React.FC = () => {
  const navigate = useNavigate();
  const { projects, loading, error, fetchProjects, createProject, deleteProject, clearError } =
    useProjectStore();

  const [searchText, setSearchText] = useState("");
  const [createOpen, setCreateOpen] = useState(false);
  const [form] = Form.useForm();

  useEffect(() => {
    fetchProjects();
  }, [fetchProjects]);

  useEffect(() => {
    if (error) {
      message.error(error);
      clearError();
    }
  }, [error, clearError]);

  const handleCreate = async () => {
    try {
      const values = await form.validateFields();
      const project = await createProject({
        title: values.title,
        citation_style: values.citation_style || "gb7714",
        target_word_count: values.target_word_count || 8000,
        discipline: values.discipline,
      });
      message.success("项目创建成功");
      setCreateOpen(false);
      form.resetFields();
      navigate(`/projects/${project.id}`);
    } catch (e: any) {
      if (e.errorFields) return;
      message.error("创建失败");
    }
  };

  const filteredProjects = projects.filter(
    (p) =>
      !searchText ||
      p.title.toLowerCase().includes(searchText.toLowerCase())
  );

  const formatDate = (dateStr?: string) => {
    if (!dateStr) return "-";
    return dayjs(dateStr).format("YYYY-MM-DD HH:mm");
  };

  if (loading && projects.length === 0) {
    return <LoadingSpinner tip="加载项目中…" />;
  }

  return (
    <div>
      {/* 页面头部 */}
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          marginBottom: 24,
        }}
      >
        <div>
          <Title level={3} style={{ margin: 0 }}>
            我的项目
          </Title>
          <Text type="secondary">共 {projects.length} 个项目</Text>
        </div>
        <Space>
          <Input
            placeholder="搜索项目…"
            prefix={<SearchOutlined />}
            value={searchText}
            onChange={(e) => setSearchText(e.target.value)}
            style={{ width: 220 }}
            allowClear
          />
          <Button type="primary" icon={<PlusOutlined />} onClick={() => setCreateOpen(true)}>
            新建项目
          </Button>
        </Space>
      </div>

      {/* 项目卡片网格 */}
      {filteredProjects.length === 0 ? (
        <Card style={{ textAlign: "center", padding: "80px 0" }}>
          <FileTextOutlined style={{ fontSize: 48, color: "#d9d9d9" }} />
          <div style={{ marginTop: 16 }}>
            <Text type="secondary">
              {searchText ? "没有匹配的项目" : "还没有项目，点击上方按钮创建第一个"}
            </Text>
          </div>
        </Card>
      ) : (
        <Row gutter={[16, 16]}>
          {filteredProjects.map((project) => (
            <Col xs={24} sm={12} lg={8} xl={6} key={project.id}>
              <Card
                hoverable
                onClick={() => navigate(`/projects/${project.id}`)}
                style={{ borderRadius: 8, height: "100%" }}
                actions={[
                  <Popconfirm
                    key="delete"
                    title="确定删除该项目？"
                    onConfirm={(e) => {
                      e?.stopPropagation();
                      deleteProject(project.id);
                    }}
                    onCancel={(e) => e?.stopPropagation()}
                  >
                    <Button
                      type="text"
                      danger
                      icon={<DeleteOutlined />}
                      onClick={(e) => e.stopPropagation()}
                    >
                      删除
                    </Button>
                  </Popconfirm>,
                ]}
              >
                <Card.Meta
                  title={
                    <Text strong ellipsis style={{ maxWidth: "100%" }}>
                      {project.title}
                    </Text>
                  }
                  description={
                    <div>
                      <div style={{ marginBottom: 8 }}>
                        <Tag color="blue">{project.discipline || "未分类"}</Tag>
                        <Tag>{project.citation_style || "gb7714"}</Tag>
                      </div>
                      <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
                        <Text type="secondary">
                          字数: {project.current_word_count || 0} / {project.target_word_count || 0}
                        </Text>
                      </div>
                      <div style={{ marginTop: 4, fontSize: 11 }}>
                        <Text type="secondary">{formatDate(project.updated_at || project.created_at)}</Text>
                      </div>
                    </div>
                  }
                />
              </Card>
            </Col>
          ))}
        </Row>
      )}

      {/* 新建项目模态框 */}
      <Modal
        title="新建项目"
        open={createOpen}
        onOk={handleCreate}
        onCancel={() => {
          setCreateOpen(false);
          form.resetFields();
        }}
        okText="创建"
        cancelText="取消"
        destroyOnHidden
      >
        <Form form={form} layout="vertical" style={{ marginTop: 16 }}>
          <Form.Item
            name="title"
            label="项目名称"
            rules={[{ required: true, message: "请输入项目名称" }]}
          >
            <Input placeholder="例如：基于深度学习的图像识别研究" />
          </Form.Item>
          <Form.Item name="discipline" label="学科领域">
            <Select placeholder="选择学科" options={DISCIPLINES.map((d) => ({ label: d, value: d }))} />
          </Form.Item>
          <Form.Item
            name="citation_style"
            label="引用格式"
            initialValue="gb7714"
          >
            <Select
              options={[
                { label: "GB/T 7714（国标）", value: "gb7714" },
                { label: "APA（美国心理学会）", value: "apa" },
                { label: "MLA（现代语言协会）", value: "mla" },
              ]}
            />
          </Form.Item>
          <Form.Item
            name="target_word_count"
            label="目标字数"
            initialValue={8000}
          >
            <InputNumber min={1000} max={100000} step={1000} style={{ width: "100%" }} />
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
};

export default Dashboard;