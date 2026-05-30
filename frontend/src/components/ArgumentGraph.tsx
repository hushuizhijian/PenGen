import React, { useMemo, useEffect, useRef } from "react";
import ReactEChartsCore from "echarts-for-react/lib/core";
import * as echarts from "echarts/core";
import { GraphChart } from "echarts/charts";
import { TooltipComponent, LegendComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";
import { Empty, Typography } from "antd";
import { ApartmentOutlined } from "@ant-design/icons";
import type { OutlineNode } from "../types";

echarts.use([GraphChart, TooltipComponent, LegendComponent, CanvasRenderer]);

const { Text } = Typography;

interface GraphNodeData {
  id: string;
  name: string;
  category: number;
  symbolSize: number;
  status: string;
  level: number;
  wordCount: number;
  claim: string;
  itemStyle?: {
    borderColor?: string;
    borderWidth?: number;
    shadowBlur?: number;
    shadowColor?: string;
  };
}

interface GraphLink {
  source: string;
  target: string;
}

const STATUS_CATEGORIES = [
  { name: "已审阅", itemStyle: { color: "#52c41a" } },
  { name: "写作中", itemStyle: { color: "#1677ff" } },
  { name: "待写", itemStyle: { color: "#bfbfbf" } },
];

function getCategoryIndex(status: string): number {
  if (status === "done") return 0;
  if (status === "writing") return 1;
  return 2;
}

function getStatusLabel(status: string): string {
  if (status === "done") return "已审阅";
  if (status === "writing") return "写作中";
  return "待写";
}

function extractCoreClaim(content: string | null, argumentSummary?: string): string {
  if (argumentSummary && argumentSummary.trim().length > 0) {
    return argumentSummary.trim();
  }
  if (content && content.trim().length > 0) {
    const sentences = content
      .split(/[。！？\.\!\?\n]/)
      .map((s) => s.trim())
      .filter((s) => s.length > 6);
    if (sentences.length > 0) {
      const claim = sentences[0];
      return claim.length > 30 ? claim.slice(0, 28) + "…" : claim;
    }
  }
  return "";
}

interface ArgumentGraphProps {
  nodes: OutlineNode[];
  activeNodeId: string | null;
  onNodeClick: (nodeId: string) => void;
}

const ArgumentGraph: React.FC<ArgumentGraphProps> = ({ nodes, activeNodeId, onNodeClick }) => {
  const chartRef = useRef<ReactEChartsCore | null>(null);

  useEffect(() => {
    if (chartRef.current) {
      const instance = chartRef.current.getEchartsInstance();
      instance.on("click", (params: any) => {
        if (params.dataType === "node" && params.data?.id) {
          onNodeClick(params.data.id);
        }
      });
      return () => {
        instance.off("click");
      };
    }
  }, [onNodeClick]);

  const { graphNodes, graphLinks } = useMemo(() => {
    if (!nodes || nodes.length === 0) return { graphNodes: [], graphLinks: [] };

    const nodeMap = new Map<string, OutlineNode>();
    nodes.forEach((n) => nodeMap.set(n.id, n));

    const dataNodes: GraphNodeData[] = nodes.map((n) => {
      const isActive = n.id === activeNodeId;
      const claim = extractCoreClaim(n.content, n.argument_summary);
      const baseStyle: GraphNodeData["itemStyle"] = isActive
        ? {
            borderColor: "#fa8c16",
            borderWidth: 3,
            shadowBlur: 12,
            shadowColor: "rgba(250, 140, 22, 0.4)",
          }
        : undefined;

      return {
        id: n.id,
        name: n.title,
        category: getCategoryIndex(n.status),
        symbolSize: Math.max(35, Math.min(70, 35 + (n.current_word_count || 0) / 50)),
        status: n.status,
        level: n.level,
        wordCount: n.current_word_count || 0,
        claim,
        itemStyle: baseStyle,
      };
    });

    const links: GraphLink[] = [];
    nodes.forEach((n) => {
      if (n.parent_id && nodeMap.has(n.parent_id)) {
        links.push({ source: n.parent_id, target: n.id });
      }
    });

    return { graphNodes: dataNodes, graphLinks: links };
  }, [nodes, activeNodeId]);

  if (nodes.length === 0) {
    return (
      <div style={{ display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", height: 200 }}>
        <ApartmentOutlined style={{ fontSize: 40, color: "#d9d9d9", marginBottom: 12 }} />
        <Text type="secondary">无大纲节点，请先生成大纲</Text>
      </div>
    );
  }

  const option = {
    tooltip: {
      trigger: "item",
      formatter: (params: any) => {
        if (params.dataType === "node") {
          const d = params.data as GraphNodeData;
          const statusTag =
            d.status === "done"
              ? '<span style="color:#52c41a">●</span> 已审阅'
              : d.status === "writing"
              ? '<span style="color:#1677ff">●</span> 写作中'
              : '<span style="color:#bfbfbf">●</span> 待写';
          let html = `<b>${d.name}</b><br/>${statusTag} · 层级 ${d.level + 1} · ${d.wordCount} 字`;
          if (d.claim) {
            html += `<br/><span style="color:#1677ff;font-size:11px;">💡 核心论点：${d.claim}</span>`;
          }
          return html;
        }
        return "";
      },
    },
    legend: {
      data: STATUS_CATEGORIES.map((c) => c.name),
      bottom: 0,
      textStyle: { fontSize: 11 },
    },
    series: [
      {
        type: "graph",
        layout: "force",
        roam: true,
        draggable: true,
        force: {
          initIterations: 100,
          repulsion: 250,
          gravity: 0.05,
          edgeLength: [120, 250],
          layoutAnimation: true,
        },
        categories: STATUS_CATEGORIES,
        data: graphNodes,
        links: graphLinks,
        label: {
          show: true,
          fontSize: 10,
          color: "#333",
          formatter: (params: any) => {
            const name: string = params.name || "";
            const displayName = name.length > 8 ? name.slice(0, 7) + "…" : name;
            const claim: string = params.data?.claim || "";
            if (claim) {
              const shortClaim = claim.length > 10 ? claim.slice(0, 9) + "…" : claim;
              return `${displayName}\n —${shortClaim}`;
            }
            return displayName;
          },
        },
        lineStyle: {
          color: "#d0d0d0",
          curveness: 0.15,
          opacity: 0.5,
          width: 1.5,
        },
        emphasis: {
          focus: "adjacency",
          itemStyle: {
            borderColor: "#fa8c16",
            borderWidth: 3,
            shadowBlur: 16,
            shadowColor: "rgba(250, 140, 22, 0.5)",
          },
          lineStyle: {
            width: 3,
            opacity: 0.9,
            color: "#1677ff",
          },
          label: {
            fontSize: 12,
            fontWeight: "bold",
            formatter: (params: any) => {
              const name: string = params.name || "";
              const claim: string = params.data?.claim || "";
              if (claim) {
                const shortClaim = claim.length > 12 ? claim.slice(0, 11) + "…" : claim;
                return `${name}\n —${shortClaim}`;
              }
              return name;
            },
          },
        },
        edgeSymbol: ["none", "arrow"],
        edgeSymbolSize: [0, 8],
      },
    ],
  };

  return (
    <div style={{ position: "relative" }}>
      <ReactEChartsCore
        ref={chartRef}
        echarts={echarts}
        option={option}
        style={{ height: 320, width: "100%" }}
        notMerge
        lazyUpdate
      />
      <div style={{ textAlign: "center", marginTop: 4 }}>
        <Text type="secondary" style={{ fontSize: 10 }}>
          🖱 拖拽 / 滚轮缩放 · 点击节点跳转编辑
        </Text>
      </div>
    </div>
  );
};

export default ArgumentGraph;