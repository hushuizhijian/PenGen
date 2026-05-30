import { useState, useEffect, useCallback } from "react";
import {
  Button,
  Table,
  Modal,
  Form,
  Input,
  InputNumber,
  Select,
  Space,
  Popconfirm,
  message,
  Tag,
} from "antd";
import { PlusOutlined, DeleteOutlined, EditOutlined } from "@ant-design/icons";
import { useNavigate } from "react-router-dom";
import {
  listProjects,
  createProject,
  deleteProject,
  ProjectItem,
} from "../api";

export default function ProjectList() {
  const [projects, setProjects] = useState<ProjectItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [modalOpen, setModalOpen] = useState(false);
  const [form] = Form.useForm();
  const navigate = useNavigate();

  const loadProjects = useCallback(async () => {
    setLoading(true);
    try {
      const data = await listProjects();
      setProjects(data);
    } catch {
      message.error("加载项目列表失败");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadProjects();
  }, [loadProjects]);

  const handleCreate = async () => {
    try {
      const values = await form.validateFields();
      await createProject(values);
      message.success("项目创建成功");
      setModalOpen(false);
      form.resetFields();
      loadProjects();
    } catch {
      // 表单验证失败
    }
  };

  const handleDelete = async (id: string) => {
    try {
      await deleteProject(id);
      message.success("删除成功");
      loadProjects();
    } catch {
      message.error("删除失败");
    }
  };

  const columns = [
    { title: "项目标题", dataIndex: "title", key: "title", ellipsis: true },
    {
      title: "引用格式",
      dataIndex: "citation_style",
      key: "citation_style",
      width: 100,
      render: (v: string) => <Tag>{v.toUpperCase()}</Tag>,
    },
    {
      title: "目标字数",
      dataIndex: "target_word_count",
      key: "target_word_count",
      width: 100,
    },
    {
      title: "当前字数",
      dataIndex: "current_word_count",
      key: "current_word_count",
      width: 100,
    },
    {
      title: "状态",
      dataIndex: "status",
      key: "status",
      width: 100,
      render: (v: string) => {
        const color =
          v === "completed" ? "green" : v === "reviewing" ? "orange" : "blue";
        return <Tag color={color}>{v}</Tag>;
      },
    },
    {
      title: "操作",
      key: "actions",
      width: 180,
      render: (_: unknown, record: ProjectItem) => (
        <Space>
          <Button
            type="link"
            icon={<EditOutlined />}
            onClick={() => navigate(`/write?projectId=${record.id}`)}
          >
            写作
          </Button>
          <Popconfirm
            title="确定删除？"
            onConfirm={() => handleDelete(record.id)}
          >
            <Button type="link" danger icon={<DeleteOutlined />} />
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <div className="page-card">
      <div
        style={{ display: "flex", justifyContent: "space-between", marginBottom: 24 }}
      >
        <h1 className="page-title" style={{ margin: 0 }}>
          论文项目管理
        </h1>
        <Button
          type="primary"
          icon={<PlusOutlined />}
          onClick={() => setModalOpen(true)}
        >
          新建项目
        </Button>
      </div>

      <Table
        columns={columns}
        dataSource={projects}
        rowKey="id"
        loading={loading}
        pagination={{ pageSize: 10 }}
      />

      <Modal
        title="新建论文项目"
        open={modalOpen}
        onOk={handleCreate}
        onCancel={() => {
          setModalOpen(false);
          form.resetFields();
        }}
        okText="创建"
        cancelText="取消"
      >
        <Form form={form} layout="vertical">
          <Form.Item
            name="title"
            label="论文标题"
            rules={[{ required: true, message: "请输入论文标题" }]}
          >
            <Input placeholder="输入论文标题" />
          </Form.Item>
          <Form.Item name="discipline" label="学科领域">
            <Input placeholder="例如：计算机科学、教育学" />
          </Form.Item>
          <Form.Item
            name="citation_style"
            label="引用格式"
            initialValue="gb7714"
          >
            <Select
              options={[
                { value: "gb7714", label: "GB/T 7714" },
                { value: "apa", label: "APA" },
                { value: "mla", label: "MLA" },
              ]}
            />
          </Form.Item>
          <Form.Item
            name="target_word_count"
            label="目标字数"
            initialValue={5000}
          >
            <InputNumber min={1000} max={50000} step={1000} style={{ width: "100%" }} />
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
}