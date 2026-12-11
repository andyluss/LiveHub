import { StatusBar } from "expo-status-bar";
import { SafeAreaProvider, SafeAreaView } from "react-native-safe-area-context";
import { TamaguiProvider, YStack } from "@livehub/ui";

import { config } from "@livehub/ui/config";
import { AppHeader, EmptyState, SearchField } from "@livehub/ui";
import { useState } from "react";

export default function App() {
  const [query, setQuery] = useState("");
  return (
    <TamaguiProvider config={config} defaultTheme="dark">
      <SafeAreaProvider>
        <SafeAreaView style={{ flex: 1 }}>
          <StatusBar style="light" />
          <YStack flex={1} backgroundColor="background" p={16} gap={16}>
            <AppHeader title="LiveHub" subtitle="React Native / Tamagui PoC" />
            <SearchField value={query} onChangeText={setQuery} placeholder="搜索条目…" />
            <EmptyState
              title={query ? "搜索接口接入中" : "原生端 PoC"}
              description={
                query
                  ? `当前查询：${query}。下一阶段接入 daemon 搜索。`
                  : "Phase 0 只验证 Tamagui 在 Expo 中的渲染与主题。"
              }
            />
          </YStack>
        </SafeAreaView>
      </SafeAreaProvider>
    </TamaguiProvider>
  );
}
