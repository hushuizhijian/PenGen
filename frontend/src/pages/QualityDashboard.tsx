import React, { useEffect } from "react";
import { useParams, useNavigate } from "react-router-dom";
import ReactEChartsCore from "echarts-for-react/lib/core";
import * as echarts from "echarts/core";
import { RadarChart, PieChart, LineChart, BarChart } from "echarts/charts";
import {
  GridComponent,
  TooltipComponent,
  TitleComponent,
  LegendComponent,
  PolarComponent,
} from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";
import {
  Typography,
  Card,
  Row,
  Col,
  Space,
  Button,
  Tag,
  Table,
  message,
  Spin,
  Tooltip,
} from "antd";
import {
  ArrowLeftOutlined,
  ReloadOutlined,
  TrophyOutlined,
  WarningOutlined,
  CheckCircleOutlined,
} from "@ant-design/icons";
import type { ColumnsType } from "antd/es/table";
import { useQualityStore } from "../stores/useQualityStore";
import type { QualityReport, StyleTrendPoint, SectionQualityReport } from "../types";

echarts.use([
  RadarChart,
  PieChart,
  LineChart,
  BarChart,
  GridComponent,
  TooltipComponent,
  TitleComponent,
  LegendComponent,
  PolarComponent,
  CanvasRenderer,
]);

const { Title, Text } = Typography;

const QualityDashboard: React.FC = () => {
  const { projectId } = useParams<{ projectId: string }>();
  const navigate = useNavigate();

  const report = useQualityStore((s) => s.report);
  const loading = useQualityStore((s) => s.loading);
  const fetchReport = useQualityStore((s) => s.fetchReport);
  const clearReport = useQualityStore((s) => s.clearReport);

  useEffect(() => {
    if (projectId) {
      fetchReport(projectId);
    }
    return () => {
      clearReport();
    };
  }, [projectId]);

  if (loading || !report) {
    return (
      <div style={{ textAlign: "center", padding: 100 }}>
        <Spin size="large" tip="加载质量报告…" />
      </div>
    );
  }

  // 论证完整性雷达图
  const argumentOption = {
    title: { text: "论证完整性", left: "center", textStyle: { fontSize: 14 } },
    radar: {
      indicator: [
        { name: "论点-论据", max: 100 },
        { name: "论据-来源", max: 100 },
        { name: "逻辑链", max: 100 },
        { name: "来源有效性", max: 100 },
      ],
      center: ["50%", "60%"],
      radius: "65%",
    },
    series: [
      {
        type: "radar",
        data: [
          {
            value: [
              report.argument_scores.claim_to_evidence,
              report.argument_scores.evidence_to_source,
              report.argument_scores.logic_chain,
              report.argument_scores.source_validity,
            ],
            name: "当前项目",
            areaStyle: { color: "rgba(22, 119, 255, 0.15)" },
            lineStyle: { color: "#1677ff", width: 2 },
            itemStyle: { color: "#1677ff" },
          },
        ],
      },
    ],
  };

  // 引用覆盖率环形图
  const citationOption = {
    title: { text: "引用覆盖率", left: "center", textStyle: { fontSize: 14 } },
    series: [
      {
        type: "pie",
        radius: ["55%", "75%"],
        center: ["50%", "60%"],
        avoidLabelOverlap: false,
        emphasis: { label: { fontSize: 36 } },
        data: [
          {
            value: report.citation_coverage,
            name: "覆盖率",
            itemStyle: { color: "#1677ff" },
          },
          {
            value: 100 - report.citation_coverage,
            name: "未覆盖",
            itemStyle: { color: "#f0f0f0" },
          },
        ],
        label: {
          show: true,
          position: "center",
          fontSize: 28,
          fontWeight: "bold",
          formatter: `{a|${report.citation_coverage}%}`,
          rich: {
            a: { fontSize: 32, fontWeight: "bold", color: "#1677ff" },
          },
        },
      },
    ],
  };

  // 风格趋势折线图
  const styleOption = {
    title: { text: "风格偏离趋势", left: "center", textStyle: { fontSize: 14 } },
    tooltip: { trigger: "axis" },
    xAxis: {
      type: "category",
      data: report.style_trend.map((p: StyleTrendPoint) => p.section_title || `§${p.section_index + 1}`),
      axisLabel: { rotate: 20, fontSize: 10 },
    },
    yAxis: {
      type: "value",
      name: "偏离度",
      axisLabel: { fontSize: 10 },
    },
    series: [
      {
        type: "line",
        data: report.style_trend.map((p: StyleTrendPoint) => p.deviation),
        smooth: true,
        lineStyle: { color: "#fa8c16", width: 2 },
        itemStyle: { color: "#fa8c16" },
        areaStyle: { color: "rgba(250, 140, 22, 0.08)" },
        markLine: {
          silent: true,
          data: [
            {
              yAxis: 3,
              lineStyle: { color: "#ff4d4f", type: "dashed" },
              label: { formatter: "警戒线", fontSize: 10 },
            },
          ],
        },
      },
    ],
  };

  // cliche 结果水平柱状图
  const clicheOption = {
    title: { text: "陈词滥调扫描", left: "center", textStyle: { fontSize: 14 } },
    tooltip: { trigger: "axis" },
    yAxis: {
      type: "category",
      data: report.cliche_results.map((c) => c.phrase),
      axisLabel: { fontSize: 9, width: 100, overflow: "truncate" },
      inverse: true,
    },
    xAxis: {
      type: "value",
      name: "出现次数",
      axisLabel: { fontSize: 10 },
    },
    series: [
      {
        type: "bar",
        data: report.cliche_results.map((c) => ({
          value: c.count,
          itemStyle: {
            color:
              c.severity === "high"
                ? "#ff4d4f"
                : c.severity === "medium"
                  ? "#fa8c16"
                  : "#52c41a",
          },
        })),
        barMaxWidth: 24,
      },
    ],
    grid: { left: 130 },
  };

  // 各节质量表格列
  const sectionColumns: ColumnsType<SectionQualityReport> = [
    {
      title: "章节",
      dataIndex: "section_title",
      key: "title",
      ellipsis: true,
    },
    {
      title: "论证评分",
      dataIndex: "argument_score",
      key: "arg",
      width: 100,
      render: (v: number) => (
        <Tag color={v >= 80 ? "success" : v >= 60 ? "warning" : "error"}>{v}</Tag>
      ),
    },
    {
      title: "引用数",
      dataIndex: "citation_count",
      key: "cit",
      width: 80,
    },
    {
      title: "风格偏离",
      dataIndex: "style_deviation",
      key: "style",
      width: 100,
      render: (v: number) => (
        <Tag color={v <= 2 ? "success" : v <= 4 ? "warning" : "error"}>{v.toFixed(1)}</Tag>
      ),
    },
    {
      title: "状态",
      dataIndex: "passed",
      key: "passed",
      width: 80,
      render: (v: boolean) =>
        v ? (
          <Tag icon={<CheckCircleOutlined />} color="success">
            通过
          </Tag>
        ) : (
          <Tag icon={<WarningOutlined />} color="error">
            待修改
          </Tag>
        ),
    },
  ];

  return (
    <div>
      {/* 顶部 */}
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          marginBottom: 24,
        }}
      >
        <Space>
          <Button
            icon={<ArrowLeftOutlined />}
            onClick={() => navigate(`/projects/${projectId}`)}
            type="text"
          >
            返回工作台
          </Button>
          <Title level={4} style={{ margin: 0 }}>
            质量监控
          </Title>
          <Tooltip title={`综合评分: ${report.overall_score}`}>
            <Tag
              color={report.overall_score >= 80 ? "success" : report.overall_score >= 60 ? "warning" : "error"}
              style={{ fontSize: 14, padding: "2px 12px" }}
            >
              <TrophyOutlined /> {report.overall_score} 分
            </Tag>
          </Tooltip>
        </Space>
        <Button
          icon={<ReloadOutlined />}
          onClick={() => projectId && fetchReport(projectId)}
        >
          刷新
        </Button>
      </div>

      {/* 四宫格图表 */}
      <Row gutter={[16, 16]}>
        <Col xs={24} lg={12}>
          <Card>
            <ReactEChartsCore
              echarts={echarts}
              option={argumentOption}
              style={{ height: 320 }}
              notMerge
            />
          </Card>
        </Col>
        <Col xs={24} lg={12}>
          <Card>
            <ReactEChartsCore
              echarts={echarts}
              option={citationOption}
              style={{ height: 320 }}
              notMerge
            />
          </Card>
        </Col>
        <Col xs={24} lg={12}>
          <Card>
            <ReactEChartsCore
              echarts={echarts}
              option={styleOption}
              style={{ height: 320 }}
              notMerge
            />
          </Card>
        </Col>
        <Col xs={24} lg={12}>
          <Card>
            {report.cliche_results.length > 0 ? (
              <ReactEChartsCore
                echarts={echarts}
                option={clicheOption}
                style={{ height: 320 }}
                notMerge
              />
            ) : (
              <div
                style={{
                  height: 320,
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                  flexDirection: "column",
                }}
              >
                <CheckCircleOutlined style={{ fontSize: 40, color: "#52c41a", marginBottom: 12 }} />
                <Text style={{ fontSize: 14 }}>陈词滥调扫描</Text>
                <Text type="secondary">未检测到陈词滥调</Text>
              </div>
            )}
          </Card>
        </Col>
      </Row>

      {/* 各节质量明细表 */}
      <Card title="各节质量明细" style={{ marginTop: 16 }}>
        <Table
          columns={sectionColumns}
          dataSource={report.section_reports.map((s, i) => ({ ...s, key: s.section_id || i }))}
          size="middle"
          pagination={false}
          locale={{ emptyText: "暂无章节质量数据" }}
        />
      </Card>
    </div>
  );
};

export default QualityDashboard;