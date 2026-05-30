import React, { useState, useEffect, useCallback } from "react";
import {
  Button,
  Table,
  Modal,
  Form,
  Input,
  Select,
  Space,
  Popconfirm,
  App,
  Tag,
  Upload,
  Typography,
  Card,
  Progress,
  Tooltip,
  Badge,
  Divider,
  Empty,
  Spin,
} from "antd";
import type { TableRowSelection } from "antd/es/table/interface";
import {
  PlusOutlined,
  DeleteOutlined,
  SearchOutlined,
  InboxOutlined,
  FileTextOutlined,
  FilePdfOutlined,
  FileWordOutlined,
  GlobalOutlined,
  CheckCircleOutlined,
  ExclamationCircleOutlined,
  SyncOutlined,
  FolderOutlined,
  FolderOpenOutlined,
  EditOutlined,
} from "@ant-design/icons";
import type { UploadProps } from "antd";
import * as knowledgeApi from "../api/knowledge";
import type { DocumentItem, FolderItem, SearchResult } from "../types";
import { LoadingSpinner } from "../components/common";

const { Title, Text } = Typography;
const { Dragger } = Upload;
const { TextArea } = Input;

const fileIcon = (type: string) => {
  switch (type) {
    case "pdf":
      return <FilePdfOutlined style={{ color: "#ff4d4f" }} />;
    case "docx":
      return <FileWordOutlined style={{ color: "#1677ff" }} />;
    case "html":
      return <GlobalOutlined style={{ color: "#52c41a" }} />;
    default:
      return <FileTextOutlined style={{ color: "#666" }} />;
  }
};

const KnowledgeBase: React.FC = () => {
  const { message } = App.useApp();
  const [documents, setDocuments] = useState<DocumentItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [folders, setFolders] = useState<FolderItem[]>([]);
  const [foldersLoading, setFoldersLoading] = useState(false);

  const [selectedFolderId, setSelectedFolderId] = useState<string | null>(null);
  const [selectedFolderName, setSelectedFolderName] = useState<string>("全部文档");

  const [modalOpen, setModalOpen] = useState(false);
  const [form] = Form.useForm();

  const [selectedIds, setSelectedIds] = useState<React.Key[]>([]);

  const [searchQuery, setSearchQuery] = useState("");
  const [searchResults, setSearchResults] = useState<SearchResult[]>([]);
  const [searching, setSearching] = useState(false);
  const [searchPanelOpen, setSearchPanelOpen] = useState(false);

  const [uploading, setUploading] = useState(false);
  const [uploadFileNames, setUploadFileNames] = useState<string[]>([]);

  const [newFolderName, setNewFolderName] = useState("");
  const [renamingFolderId, setRenamingFolderId] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState("");

  const loadFolders = useCallback(async () => {
    setFoldersLoading(true);
    try {
      const data = await knowledgeApi.listFolders();
      setFolders(data);
    } catch {
      message.error("加载文件夹失败");
    } finally {
      setFoldersLoading(false);
    }
  }, []);

  const loadDocs = useCallback(async (folderId?: string | null) => {
    setLoading(true);
    try {
      const data = await knowledgeApi.listDocuments(folderId ?? undefined);
      setDocuments(data);
    } catch {
      message.error("加载知识库失败");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadFolders();
    loadDocs(null);
  }, [loadFolders, loadDocs]);

  const selectFolder = useCallback(
    (folderId: string | null, folderName: string) => {
      setSelectedFolderId(folderId);
      setSelectedFolderName(folderName);
      setSelectedIds([]);
      loadDocs(folderId);
    },
    [loadDocs]
  );

  const handleUpload: UploadProps["customRequest"] = async (options) => {
    const { file, onSuccess, onError } = options as any;
    setUploading(true);
    setUploadFileNames((prev) => [...prev, file.name]);
    try {
      const doc = await knowledgeApi.uploadDocument(file as File, selectedFolderId ?? undefined);
      message.success(`${file.name} 上传成功`);
      onSuccess?.(doc);
      loadDocs(selectedFolderId);
      loadFolders();
    } catch (err: any) {
      console.error("[DOCX Upload Error]", err?.message, err);
      message.error(err?.message || `${file.name} 上传失败`);
      onError?.(err);
    } finally {
      setUploading(false);
      setUploadFileNames((prev) => prev.filter((n) => n !== file.name));
    }
  };

  const handleAdd = async () => {
    try {
      const values = await form.validateFields();
      const fileName = values.file_name.endsWith(".txt") ? values.file_name : `${values.file_name}.txt`;
      const fileType = values.file_type || "txt";
      const autoPath = `knowledge/${Date.now()}_${fileName}`;
      await knowledgeApi.addDocument({
        file_name: fileName,
        file_path: autoPath,
        file_type: fileType,
        content: values.content,
        folder_id: selectedFolderId ?? undefined,
      });
      message.success("文档添加成功");
      setModalOpen(false);
      form.resetFields();
      loadDocs(selectedFolderId);
      loadFolders();
    } catch {
      // 表单验证失败
    }
  };

  const handleDelete = async (id: string) => {
    try {
      await knowledgeApi.deleteDocument(id);
      message.success("删除成功");
      setSelectedIds((prev) => prev.filter((sid) => sid !== id));
      loadDocs(selectedFolderId);
      loadFolders();
    } catch {
      message.error("删除失败");
    }
  };

  const handleBatchDelete = async () => {
    try {
      for (const id of selectedIds) {
        await knowledgeApi.deleteDocument(id as string);
      }
      message.success(`已删除 ${selectedIds.length} 个文档`);
      setSelectedIds([]);
      loadDocs(selectedFolderId);
      loadFolders();
    } catch {
      message.error("批量删除失败");
    }
  };

  const handleSearch = async () => {
    if (!searchQuery.trim()) return;
    setSearching(true);
    try {
      const results = await knowledgeApi.searchKnowledge({
        query: searchQuery,
        top_k: 10,
      });
      setSearchResults(results);
    } catch {
      message.error("检索失败");
    } finally {
      setSearching(false);
    }
  };

  const handleCreateFolder = async () => {
    if (!newFolderName.trim()) {
      message.warning("请输入文件夹名称");
      return;
    }
    try {
      await knowledgeApi.createFolder({ name: newFolderName.trim() });
      setNewFolderName("");
      message.success("文件夹创建成功");
      loadFolders();
    } catch {
      message.error("创建文件夹失败");
    }
  };

  const handleRenameFolder = async (folderId: string) => {
    if (!renameValue.trim()) {
      setRenamingFolderId(null);
      return;
    }
    try {
      await knowledgeApi.renameFolder(folderId, { name: renameValue.trim() });
      message.success("重命名成功");
      setRenamingFolderId(null);
      loadFolders();
    } catch {
      message.error("重命名失败");
    }
  };

  const handleDeleteFolder = async (folderId: string) => {
    try {
      await knowledgeApi.deleteFolder(folderId);
      message.success("文件夹已删除");
      if (selectedFolderId === folderId) {
        setSelectedFolderId(null);
        setSelectedFolderName("全部文档");
        loadDocs(null);
      }
      loadFolders();
    } catch {
      message.error("删除文件夹失败");
    }
  };

  const indexedCount = documents.filter((d) => d.indexed).length;
  const allDocsCount = documents.length;
  const indexPercent = allDocsCount > 0 ? Math.round((indexedCount / allDocsCount) * 100) : 0;

  const rowSelection: TableRowSelection<DocumentItem> = {
    selectedRowKeys: selectedIds,
    onChange: setSelectedIds,
  };

  const columns = [
    {
      title: "文件名",
      dataIndex: "file_name",
      key: "file_name",
      ellipsis: true,
      render: (name: string, record: DocumentItem) => (
        <Space>
          {fileIcon(record.file_type)}
          <Text ellipsis style={{ maxWidth: 260 }}>
            {name}
          </Text>
          {uploadFileNames.includes(name) && (
            <SyncOutlined spin style={{ color: "#1677ff", fontSize: 12 }} />
          )}
        </Space>
      ),
    },
    {
      title: "类型",
      dataIndex: "file_type",
      key: "file_type",
      width: 70,
      render: (v: string) => <Tag>{v.toUpperCase()}</Tag>,
    },
    {
      title: "分块数",
      dataIndex: "chunk_count",
      key: "chunk_count",
      width: 70,
    },
    {
      title: "索引",
      dataIndex: "indexed",
      key: "indexed",
      width: 90,
      render: (indexed: boolean) =>
        indexed ? (
          <Tag color="success" icon={<CheckCircleOutlined />}>
            已索引
          </Tag>
        ) : (
          <Tag color="warning" icon={<ExclamationCircleOutlined />}>
            未索引
          </Tag>
        ),
    },
    {
      title: "操作",
      key: "actions",
      width: 60,
      render: (_: unknown, record: DocumentItem) => (
        <Popconfirm title="确定删除？" onConfirm={() => handleDelete(record.id)}>
          <Button type="link" danger icon={<DeleteOutlined />} size="small" />
        </Popconfirm>
      ),
    },
  ];

  if (loading && documents.length === 0 && foldersLoading) {
    return <LoadingSpinner tip="加载知识库中…" />;
  }

  return (
    <div style={{ height: "calc(100vh - 80px)", display: "flex", flexDirection: "column" }}>
      {/* 页面头部 */}
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          marginBottom: 16,
          flexShrink: 0,
        }}
      >
        <div>
          <Title level={3} style={{ margin: 0 }}>
            知识库
          </Title>
          <Text type="secondary">
            {selectedFolderName !== "全部文档" && (
              <span>
                <FolderOpenOutlined /> {selectedFolderName} ·{" "}
              </span>
            )}
            {allDocsCount} 个文档
            {uploading && (
              <span style={{ marginLeft: 8 }}>
                <SyncOutlined spin /> 上传中 ({uploadFileNames.length} 个文件)…
              </span>
            )}
          </Text>
        </div>
        <Space>
          {selectedIds.length > 0 && (
            <Popconfirm
              title={`确定删除选中的 ${selectedIds.length} 个文档？`}
              onConfirm={handleBatchDelete}
            >
              <Button danger icon={<DeleteOutlined />}>
                批量删除 ({selectedIds.length})
              </Button>
            </Popconfirm>
          )}
          <Button
            icon={<SearchOutlined />}
            onClick={() => setSearchPanelOpen(!searchPanelOpen)}
            type={searchPanelOpen ? "primary" : "default"}
          >
            检索
          </Button>
          <Button icon={<PlusOutlined />} onClick={() => setModalOpen(true)}>
            手动录入
          </Button>
        </Space>
      </div>

      {/* 索引进度 */}
      {allDocsCount > 0 && (
        <Card style={{ marginBottom: 16, flexShrink: 0 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
            <Text>索引进度</Text>
            <Progress
              percent={indexPercent}
              style={{ flex: 1, marginBottom: 0 }}
              size="small"
              strokeColor={indexPercent === 100 ? "#52c41a" : "#1677ff"}
            />
            <Text type="secondary">
              {indexedCount} / {allDocsCount}
            </Text>
          </div>
        </Card>
      )}

      {/* 搜索面板 */}
      {searchPanelOpen && (
        <Card style={{ marginBottom: 16, flexShrink: 0 }}>
          <div style={{ display: "flex", gap: 8 }}>
            <TextArea
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="输入检索关键词或问题…"
              rows={2}
              style={{ flex: 1 }}
              onPressEnter={handleSearch}
            />
            <Button
              type="primary"
              icon={<SearchOutlined />}
              onClick={handleSearch}
              loading={searching}
              disabled={!searchQuery.trim()}
            >
              检索
            </Button>
          </div>
          {searchResults.length > 0 && (
            <div style={{ marginTop: 12 }}>
              <Text type="secondary" style={{ fontSize: 12 }}>
                检索结果 ({searchResults.length})
              </Text>
              <div style={{ maxHeight: 200, overflow: "auto", marginTop: 8 }}>
                {searchResults.map((r) => (
                  <div
                    key={r.chunk_id}
                    style={{
                      padding: "8px 0",
                      borderBottom: "1px solid #f0f0f0",
                    }}
                  >
                    <div style={{ display: "flex", justifyContent: "space-between", marginBottom: 4 }}>
                      <Text strong style={{ fontSize: 12 }}>
                        {r.source_file}
                      </Text>
                      <Tag style={{ fontSize: 10, lineHeight: "16px" }}>
                        相关度: {(r.score * 100).toFixed(0)}%
                      </Tag>
                    </div>
                    <Text
                      style={{
                        fontSize: 12,
                        color: "#666",
                        lineHeight: 1.6,
                        display: "-webkit-box",
                        WebkitLineClamp: 2,
                        WebkitBoxOrient: "vertical",
                        overflow: "hidden",
                      } as React.CSSProperties}
                    >
                      {r.content}
                    </Text>
                  </div>
                ))}
              </div>
            </div>
          )}
        </Card>
      )}

      {/* 主体：两栏布局 */}
      <div style={{ display: "flex", gap: 16, flex: 1, minHeight: 0 }}>
        {/* 左侧：文件夹面板 */}
        <Card
          title={
            <Space>
              <FolderOutlined />
              <span>文件夹</span>
            </Space>
          }
          style={{ width: 240, flexShrink: 0, display: "flex", flexDirection: "column" }}
          bodyStyle={{ flex: 1, overflow: "auto", padding: "12px 0" }}
        >
          {/* 新建文件夹 */}
          <div style={{ display: "flex", gap: 4, padding: "0 12px", marginBottom: 12 }}>
            <Input
              placeholder="新建文件夹"
              value={newFolderName}
              onChange={(e) => setNewFolderName(e.target.value)}
              onPressEnter={handleCreateFolder}
              size="small"
              style={{ flex: 1 }}
            />
            <Button
              type="primary"
              icon={<PlusOutlined />}
              size="small"
              onClick={handleCreateFolder}
              disabled={!newFolderName.trim()}
            />
          </div>

          <Divider style={{ margin: "0 0 8px 0" }} />

          {/* 全部文档入口 */}
          <div
            onClick={() => selectFolder(null, "全部文档")}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              backgroundColor: selectedFolderId === null ? "#e6f4ff" : "transparent",
              borderRadius: 0,
              display: "flex",
              alignItems: "center",
              gap: 8,
              fontWeight: selectedFolderId === null ? 600 : 400,
              color: selectedFolderId === null ? "#1677ff" : "#333",
              fontSize: 13,
            }}
          >
            <FolderOutlined />
            <span style={{ flex: 1 }}>全部文档</span>
          </div>

          <Divider style={{ margin: "4px 0 8px 0" }} />

          {/* 文件夹列表 */}
          {foldersLoading ? (
            <div style={{ textAlign: "center", padding: 16 }}>
              <Spin size="small" />
            </div>
          ) : folders.length === 0 ? (
            <div style={{ padding: "16px 12px", textAlign: "center" }}>
              <Text type="secondary" style={{ fontSize: 12 }}>
                暂无文件夹
              </Text>
            </div>
          ) : (
            folders.map((folder) => {
              const isSelected = selectedFolderId === folder.id;
              const isRenaming = renamingFolderId === folder.id;
              return (
                <div
                  key={folder.id}
                  onClick={() => !isRenaming && selectFolder(folder.id, folder.name)}
                  style={{
                    padding: "6px 16px",
                    cursor: isRenaming ? "default" : "pointer",
                    backgroundColor: isSelected ? "#e6f4ff" : "transparent",
                    borderRadius: 0,
                    display: "flex",
                    alignItems: "center",
                    gap: 8,
                    fontWeight: isSelected ? 600 : 400,
                    color: isSelected ? "#1677ff" : "#333",
                    fontSize: 13,
                  }}
                >
                  {isSelected ? (
                    <FolderOpenOutlined style={{ color: "#1677ff" }} />
                  ) : (
                    <FolderOutlined />
                  )}
                  {isRenaming ? (
                    <Input
                      size="small"
                      value={renameValue}
                      onChange={(e) => setRenameValue(e.target.value)}
                      onPressEnter={() => handleRenameFolder(folder.id)}
                      onBlur={() => handleRenameFolder(folder.id)}
                      autoFocus
                      style={{ flex: 1, fontSize: 12 }}
                      onClick={(e) => e.stopPropagation()}
                    />
                  ) : (
                    <>
                      <span style={{ flex: 1, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                        {folder.name}
                      </span>
                      <Badge
                        count={folder.document_count}
                        style={{ backgroundColor: "#1677ff", fontSize: 10 }}
                        size="small"
                      />
                      <Tooltip title="重命名">
                        <Button
                          type="text"
                          size="small"
                          icon={<EditOutlined style={{ fontSize: 11 }} />}
                          onClick={(e) => {
                            e.stopPropagation();
                            setRenamingFolderId(folder.id);
                            setRenameValue(folder.name);
                          }}
                          style={{ opacity: 0.5, padding: "0 2px", minWidth: 20, height: 20 }}
                        />
                      </Tooltip>
                      <Popconfirm
                        title="确定删除此文件夹？"
                        onConfirm={(e) => {
                          e?.stopPropagation();
                          handleDeleteFolder(folder.id);
                        }}
                        onCancel={(e) => e?.stopPropagation()}
                      >
                        <Button
                          type="text"
                          size="small"
                          danger
                          icon={<DeleteOutlined style={{ fontSize: 11 }} />}
                          onClick={(e) => e.stopPropagation()}
                          style={{ opacity: 0.5, padding: "0 2px", minWidth: 20, height: 20 }}
                        />
                      </Popconfirm>
                    </>
                  )}
                </div>
              );
            })
          )}
        </Card>

        {/* 右侧：文件列表 */}
        <Card
          title={
            <Space>
              <FolderOpenOutlined />
              <span>{selectedFolderName}</span>
              <Text type="secondary" style={{ fontSize: 12 }}>
                ({allDocsCount} 个文件)
              </Text>
            </Space>
          }
          style={{ flex: 1, display: "flex", flexDirection: "column" }}
          bodyStyle={{ flex: 1, overflow: "auto", padding: "16px" }}
        >
          {/* 拖拽上传区 */}
          <Dragger
            multiple
            customRequest={handleUpload}
            showUploadList={false}
            accept=".pdf,.docx,.txt,.md,.html,.htm"
            style={{ marginBottom: 16 }}
          >
            <p className="ant-upload-drag-icon">
              <InboxOutlined />
            </p>
            <p style={{ fontSize: 14 }}>点击或拖拽文件到此处上传</p>
            <p style={{ color: "#999", fontSize: 12 }}>
              上传到 {selectedFolderName === "全部文档" ? "未分类" : selectedFolderName}
            </p>
          </Dragger>

          {/* 文档表格 */}
          <Table
            rowSelection={rowSelection}
            columns={columns}
            dataSource={documents}
            rowKey="id"
            loading={loading}
            pagination={allDocsCount > 10 ? { pageSize: 10 } : false}
            size="small"
            locale={{ emptyText: <Empty description="此文件夹暂无文档" image={Empty.PRESENTED_IMAGE_SIMPLE} /> }}
          />
        </Card>
      </div>

      {/* 手动录入模态框 */}
      <Modal
        title="手动录入文档"
        open={modalOpen}
        onOk={handleAdd}
        onCancel={() => {
          setModalOpen(false);
          form.resetFields();
        }}
        okText="添加"
        cancelText="取消"
        destroyOnHidden
      >
        <Form form={form} layout="vertical">
          <Form.Item
            name="file_name"
            label="文档名称"
            rules={[{ required: true, message: "请输入文档名称" }]}
          >
            <Input placeholder="量子计算论文" addonAfter=".txt" />
          </Form.Item>
          <Form.Item name="file_type" label="文件类型" initialValue="txt">
            <Select
              options={[
                { value: "txt", label: "纯文本 (TXT)" },
                { value: "pdf", label: "PDF" },
                { value: "docx", label: "Word (DOCX)" },
                { value: "html", label: "网页 (HTML)" },
                { value: "md", label: "Markdown" },
              ]}
            />
          </Form.Item>
          <Form.Item
            name="content"
            label="文档内容"
            rules={[{ required: true, message: "请输入文档内容" }]}
          >
            <TextArea rows={8} placeholder="在此粘贴或输入文档内容..." />
          </Form.Item>
          <Form.Item>
            <Text type="secondary" style={{ fontSize: 11 }}>
              文件路径自动生成，无需手动输入。当前归档到：
              {selectedFolderId
                ? ` ${selectedFolderName}`
                : " 未分类"}
            </Text>
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
};

export default KnowledgeBase;