import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  transpilePackages: ["@kb/ui", "@kb/api-client"],
};

export default nextConfig;
