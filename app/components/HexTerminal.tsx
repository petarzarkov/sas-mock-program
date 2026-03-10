import { useEffect, useRef, useState } from "react";
import { Box, Button, Flex, Text } from "@chakra-ui/react";
import { directionColor, HexLogEntry } from "@/types/sas";

interface HexTerminalProps {
  entries: HexLogEntry[];
  onClear: () => void;
}

export function HexTerminal({ entries, onClear }: HexTerminalProps) {
  const [paused, setPaused] = useState(false);
  const bottomRef = useRef<HTMLDivElement>(null);

  // Auto-scroll to bottom whenever new entries arrive (unless paused).
  useEffect(() => {
    if (!paused && bottomRef.current) {
      bottomRef.current.scrollIntoView({ behavior: "smooth" });
    }
  }, [entries, paused]);

  return (
    <Box
      borderTop="1px solid"
      borderColor="gray.700"
      h="220px"
      display="flex"
      flexDirection="column"
      bg="gray.950"
      flexShrink={0}
    >
      {/* Toolbar */}
      <Flex
        px={3}
        py={1}
        align="center"
        justify="space-between"
        borderBottom="1px solid"
        borderColor="gray.800"
        bg="gray.900"
      >
        <Text fontSize="xs" color="gray.400" fontFamily="mono" letterSpacing="wider">
          HEX TERMINAL — {entries.length} entries
        </Text>
        <Flex gap={2}>
          <Button
            size="xs"
            variant="ghost"
            colorScheme={paused ? "yellow" : "gray"}
            onClick={() => setPaused((p) => !p)}
          >
            {paused ? "Resume" : "Pause"}
          </Button>
          <Button size="xs" variant="ghost" colorScheme="gray" onClick={onClear}>
            Clear
          </Button>
        </Flex>
      </Flex>

      {/* Scrollable log */}
      <Box overflowY="auto" flex="1" px={3} py={2}>
        {entries.length === 0 ? (
          <Text color="gray.700" fontSize="xs" fontFamily="mono" fontStyle="italic">
            Waiting for data...
          </Text>
        ) : (
          entries.map((entry) => (
            <LogRow key={entry.id} entry={entry} />
          ))
        )}
        <div ref={bottomRef} />
      </Box>
    </Box>
  );
}

function LogRow({ entry }: { entry: HexLogEntry }) {
  const time = new Date(entry.timestamp).toISOString().substring(11, 23);
  const color = directionColor(entry.direction);

  return (
    <Flex
      fontFamily="mono"
      fontSize="xs"
      lineHeight="1.6"
      gap={2}
      _hover={{ bg: "gray.800" }}
      px={1}
    >
      <Text color="gray.600" flexShrink={0} w="100px">
        {time}
      </Text>
      <Text color={color} flexShrink={0} w="36px">
        {entry.direction}
      </Text>
      {entry.bytes && (
        <Text color={color} flexShrink={0} fontWeight="bold">
          {entry.bytes}
        </Text>
      )}
      <Text color="gray.400">{entry.label}</Text>
    </Flex>
  );
}
