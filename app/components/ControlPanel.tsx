import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Box,
  Button,
  Fieldset,
  Flex,
  Heading,
  RadioGroup,
  Stack,
  Text,
} from "@chakra-ui/react";

import { EgmState, WorkerMode } from "@/types/sas";

const QUICK_POLLS = [
  { label: "Send Meters (0x1F)", id: 0x1f },
  { label: "Send Bills (0x2F)", id: 0x2f },
  { label: "ROM Signature (0x1E)", id: 0x1e },
  { label: "Total Games (0x56)", id: 0x56 },
];

interface ControlPanelProps {
  egmState: EgmState;
  onStateChange: (s: EgmState) => void;
}

export function ControlPanel({ egmState, onStateChange }: ControlPanelProps) {
  const [loading, setLoading] = useState(false);
  const [addressInput, setAddressInput] = useState(egmState.address.toString());
  const [availablePorts, setAvailablePorts] = useState<string[]>([]);
  const [selectedPort, setSelectedPort] = useState<string>(egmState.portName ?? "");
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  // Fetch available ports once on mount and whenever mode switches to Live.
  useEffect(() => {
    if (egmState.mode === "Live") {
      refreshPorts();
    }
  }, [egmState.mode]);

  const refreshPorts = async () => {
    try {
      const ports = await invoke<string[]>("list_ports");
      setAvailablePorts(ports);
    } catch {
      setAvailablePorts([]);
    }
  };

  const handleTogglePolling = async () => {
    setLoading(true);
    setErrorMsg(null);
    try {
      if (egmState.isPolling) {
        await invoke("stop_polling");
        onStateChange({ ...egmState, isPolling: false });
      } else {
        await invoke("start_polling");
        onStateChange({ ...egmState, isPolling: true });
      }
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleAddressChange = async () => {
    const addr = parseInt(addressInput, 10);
    if (isNaN(addr) || addr < 0 || addr > 127) return;
    try {
      await invoke("change_sas_address", { addr });
      onStateChange({ ...egmState, address: addr });
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleModeChange = async (value: string) => {
    const mode = value as WorkerMode;
    try {
      await invoke("set_worker_mode", { mode });
      onStateChange({ ...egmState, mode });
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handlePortSelect = async (port: string) => {
    setSelectedPort(port);
    try {
      await invoke("set_port_name", { port });
      onStateChange({ ...egmState, portName: port });
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleLongPoll = async (pollId: number) => {
    try {
      await invoke("send_long_poll", { pollId });
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const isLive = egmState.mode === "Live";

  return (
    <Flex
      direction="column"
      gap={4}
      p={4}
      h="100%"
      borderRight="1px solid"
      borderColor="gray.700"
      minW="260px"
      maxW="280px"
      overflowY="auto"
    >
      <Heading size="md" color="cyan.300">
        SAS Controls
      </Heading>

      {/* --- Error banner --- */}
      {errorMsg && (
        <Box bg="red.900" border="1px solid" borderColor="red.600" borderRadius="md" p={2}>
          <Text fontSize="xs" color="red.200">{errorMsg}</Text>
        </Box>
      )}

      {/* --- Polling toggle --- */}
      <Button
        w="100%"
        colorPalette={egmState.isPolling ? "red" : "green"}
        loading={loading}
        onClick={handleTogglePolling}
        disabled={isLive && !selectedPort && !egmState.isPolling}
      >
        {egmState.isPolling ? "Stop Polling" : "Start Polling"}
      </Button>

      {/* --- SAS Address --- */}
      <Fieldset.Root>
        <Fieldset.Legend fontSize="sm" color="gray.400">SAS Address (0–127)</Fieldset.Legend>
        <Flex gap={2}>
          <input
            type="number"
            min={0}
            max={127}
            value={addressInput}
            onChange={(e) => setAddressInput(e.target.value)}
            disabled={egmState.isPolling}
            style={{
              background: "transparent",
              color: "white",
              border: "1px solid #4a5568",
              borderRadius: "6px",
              padding: "4px 12px",
              flex: 1,
              fontSize: "0.875rem",
              outline: "none",
              minWidth: 0,
            }}
          />
          <Button size="sm" onClick={handleAddressChange} disabled={egmState.isPolling}>
            Set
          </Button>
        </Flex>
      </Fieldset.Root>

      {/* --- Worker Mode --- */}
      <Fieldset.Root>
        <Fieldset.Legend fontSize="sm" color="gray.400">Worker Mode</Fieldset.Legend>
        <RadioGroup.Root
          value={egmState.mode}
          onValueChange={({ value }) => value && handleModeChange(value)}
          disabled={egmState.isPolling}
        >
          <Stack direction="column" gap={1}>
            <RadioGroup.Item value="Mock">
              <RadioGroup.ItemHiddenInput />
              <RadioGroup.ItemIndicator />
              <RadioGroup.ItemText fontSize="sm">Mock (no hardware)</RadioGroup.ItemText>
            </RadioGroup.Item>
            <RadioGroup.Item value="Live">
              <RadioGroup.ItemHiddenInput />
              <RadioGroup.ItemIndicator />
              <RadioGroup.ItemText fontSize="sm">Live (serial port)</RadioGroup.ItemText>
            </RadioGroup.Item>
          </Stack>
        </RadioGroup.Root>
      </Fieldset.Root>

      {/* --- COM Port selector (active in Live mode) --- */}
      <Fieldset.Root>
        <Flex align="center" justify="space-between" mb={1}>
          <Fieldset.Legend fontSize="sm" color="gray.400" mb={0}>COM Port</Fieldset.Legend>
          {isLive && (
            <Button size="xs" variant="ghost" onClick={refreshPorts} disabled={egmState.isPolling}>
              Refresh
            </Button>
          )}
        </Flex>

        {isLive ? (
          availablePorts.length > 0 ? (
            <Stack direction="column" gap={1}>
              {availablePorts.map((port) => (
                <Box
                  key={port}
                  as="button"
                  onClick={() => !egmState.isPolling && handlePortSelect(port)}
                  px={3}
                  py={1}
                  borderRadius="md"
                  border="1px solid"
                  fontSize="sm"
                  fontFamily="mono"
                  textAlign="left"
                  cursor={egmState.isPolling ? "not-allowed" : "pointer"}
                  borderColor={selectedPort === port ? "cyan.400" : "gray.600"}
                  bg={selectedPort === port ? "cyan.900" : "gray.800"}
                  color={selectedPort === port ? "cyan.200" : "gray.300"}
                  _hover={egmState.isPolling ? {} : { borderColor: "cyan.500" }}
                >
                  {port}
                </Box>
              ))}
            </Stack>
          ) : (
            <Text fontSize="xs" color="gray.600" fontStyle="italic">
              No ports found — click Refresh
            </Text>
          )
        ) : (
          <Text fontSize="xs" color="gray.600" fontStyle="italic" px={1}>
            N/A in Mock mode
          </Text>
        )}
      </Fieldset.Root>

      {/* --- Quick Long Polls --- */}
      <Box>
        <Text fontSize="sm" color="gray.400" mb={2}>Long Polls</Text>
        <Stack direction="column" gap={2}>
          {QUICK_POLLS.map((poll) => (
            <Button
              key={poll.id}
              size="sm"
              variant="outline"
              disabled={!egmState.isPolling}
              onClick={() => handleLongPoll(poll.id)}
            >
              {poll.label}
            </Button>
          ))}
        </Stack>
      </Box>
    </Flex>
  );
}
