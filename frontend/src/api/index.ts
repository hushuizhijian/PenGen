import axios from "axios";

let globalMessageApi: any = null;

const configuredApiBaseUrl = import.meta.env.VITE_API_BASE_URL?.trim().replace(/\/+$/, "");

const resolveApiBasePath = (): string => {
  if (configuredApiBaseUrl) {
    return `${configuredApiBaseUrl}/api`;
  }

  return "/api";
};

export const buildBackendUrl = (path: string): string => {
  const normalizedPath = path.startsWith("/") ? path : `/${path}`;

  if (configuredApiBaseUrl) {
    return `${configuredApiBaseUrl}${normalizedPath}`;
  }

  return normalizedPath;
};

/// 在 React App 组件挂载后注入 Ant App 的 message 实例，供拦截器使用
export const initGlobalMessageApi = (api: any) => {
  globalMessageApi = api;
};

const api = axios.create({
  baseURL: resolveApiBasePath(),
  timeout: 30000,
});

api.interceptors.response.use(
  (response) => {
    if (response.data && typeof response.data === "object" && "success" in response.data) {
      if (!response.data.success) {
        const errorMsg = response.data.message || "请求失败";
        if (globalMessageApi) {
          globalMessageApi.error(errorMsg);
        } else {
          console.error("[API Error]", errorMsg);
        }
        return Promise.reject(new Error(errorMsg));
      }
    }
    return response;
  },
  (error) => {
    const msg = error.response?.data?.message || error.message || "网络错误";
    if (globalMessageApi) {
      globalMessageApi.error(msg);
    } else {
      console.error("[API Error]", msg);
    }
    return Promise.reject(error);
  },
);

export default api;
