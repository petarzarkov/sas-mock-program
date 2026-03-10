import { useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Box, Flex } from "@chakra-ui/react";

import { useTauriEvents } from "@/hooks/useTauriEvents";
import { ControlPanel } from "@/components/ControlPanel";
import { MeterGrid } from "@/components/MeterGrid";
import { HexTerminal } from "@/components/HexTerminal";
import { EgmState } from "@/types/sas";

export default function App() {
  const { logEntries, egmState, clearLog, setEgmState } = useTauriEvents();

  // Hydrate initial EGM state from the backend on first render.
  useEffect(() => {
    invoke<EgmState>("get_egm_state")
      .then(setEgmState)
      .catch(console.error);
  }, []);

  return (
    <Flex direction="column" h="100vh" bg="gray.900" color="white" overflow="hidden">
      {/* Main content area: sidebar + meters */}
      <Flex flex="1" overflow="hidden">
        {/* Left sidebar: controls */}
        <ControlPanel
          egmState={egmState}
          onStateChange={setEgmState}
        />

        {/* Main panel: meters */}
        <MeterGrid egmState={egmState} />
      </Flex>

      {/* Bottom panel: hex terminal */}
      <Box flexShrink={0}>
        <HexTerminal entries={logEntries} onClear={clearLog} />
      </Box>
    </Flex>
  );
}
