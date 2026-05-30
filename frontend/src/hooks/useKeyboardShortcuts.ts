import { useEffect, useCallback } from "react";
import { useNavigate } from "react-router-dom";
import { useAppStore } from "../stores/useAppStore";
import { useSettingsStore } from "../stores/useSettingsStore";
import { useProjectStore } from "../stores/useProjectStore";

export interface KeyBinding {
  key: string;
  ctrlKey?: boolean;
  shiftKey?: boolean;
  altKey?: boolean;
  handler: () => void;
  description: string;
}

export function useKeyboardShortcuts() {
  const navigate = useNavigate();
  const setSettingsOpen = useSettingsStore((s) => s.setSettingsOpen);
  const setLlmConsoleOpen = useAppStore((s) => s.setLlmConsoleOpen);
  const setHelpOpen = useAppStore((s) => s.setHelpOpen);

  const bindings: KeyBinding[] = [
    {
      key: "k",
      ctrlKey: true,
      handler: () => {
        const input = document.querySelector<HTMLInputElement>("#global-search");
        input?.focus();
      },
      description: "全局搜索",
    },
    {
      key: "n",
      ctrlKey: true,
      handler: () => navigate("/"),
      description: "返回首页",
    },
    {
      key: ",",
      ctrlKey: true,
      handler: () => setSettingsOpen(true),
      description: "打开设置",
    },
    {
      key: "l",
      ctrlKey: true,
      shiftKey: true,
      handler: () => setLlmConsoleOpen(true),
      description: "LLM 控制台",
    },
    {
      key: "/",
      ctrlKey: true,
      handler: () => setHelpOpen(true),
      description: "打开帮助",
    },
    {
      key: "Escape",
      handler: () => {
        setSettingsOpen(false);
        setLlmConsoleOpen(false);
        setHelpOpen(false);
      },
      description: "关闭弹窗",
    },
  ];

  const handleKeyDown = useCallback(
    (e: KeyboardEvent) => {
      const target = e.target as HTMLElement;
      // 在输入框中不触发快捷键
      if (
        target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.isContentEditable
      ) {
        if (e.key === "Escape") {
          (target as HTMLInputElement).blur();
        }
        return;
      }

      for (const binding of bindings) {
        const ctrlMatch = binding.ctrlKey ? e.ctrlKey || e.metaKey : !e.ctrlKey && !e.metaKey;
        const shiftMatch = binding.shiftKey ? e.shiftKey : !e.shiftKey;
        const altMatch = binding.altKey ? e.altKey : !e.altKey;

        if (
          e.key.toLowerCase() === binding.key.toLowerCase() &&
          ctrlMatch &&
          shiftMatch &&
          altMatch
        ) {
          e.preventDefault();
          binding.handler();
          break;
        }
      }
    },
    [navigate, setSettingsOpen, setLlmConsoleOpen, setHelpOpen]
  );

  useEffect(() => {
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [handleKeyDown]);

  return bindings;
}