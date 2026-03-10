import { Badge, Box, Flex, Heading, SimpleGrid, Stat, Text } from "@chakra-ui/react";
import { EgmState } from "@/types/sas";

interface MeterGridProps {
  egmState: EgmState;
}

interface MeterCardProps {
  label: string;
  value: string | number;
  helpText?: string;
}

function MeterCard({ label, value, helpText }: MeterCardProps) {
  return (
    <Box
      bg="gray.800"
      borderRadius="lg"
      p={4}
      border="1px solid"
      borderColor="gray.700"
    >
      <Stat.Root>
        <Stat.Label color="gray.400" fontSize="xs" textTransform="uppercase" letterSpacing="wider">
          {label}
        </Stat.Label>
        <Stat.ValueText color="white" fontSize="2xl" fontWeight="bold" fontFamily="mono">
          {value}
        </Stat.ValueText>
        {helpText && (
          <Stat.HelpText color="gray.500" fontSize="xs">
            {helpText}
          </Stat.HelpText>
        )}
      </Stat.Root>
    </Box>
  );
}

export function MeterGrid({ egmState }: MeterGridProps) {
  const statusColor =
    egmState.isPolling ? "green" : "gray";

  const statusLabel = egmState.isPolling ? "Polling" : "Stopped";

  return (
    <Box flex="1" p={4} overflowY="auto">
      {/* Header row */}
      <Flex align="center" justify="space-between" mb={4}>
        <Heading size="md" color="white">
          EGM Meters
        </Heading>
        <Flex align="center" gap={3}>
          <Text fontSize="sm" color="gray.400">
            Addr: <Text as="span" color="cyan.300" fontFamily="mono">
              0x{egmState.address.toString(16).padStart(2, "0").toUpperCase()}
            </Text>
          </Text>
          <Text fontSize="sm" color="gray.400">
            Mode: <Text as="span" color="cyan.300">{egmState.mode}</Text>
          </Text>
          <Badge colorScheme={statusColor} variant="subtle" px={3} py={1} borderRadius="full">
            {statusLabel}
          </Badge>
        </Flex>
      </Flex>

      {/* Accounting meters */}
      <SimpleGrid columns={{ base: 1, md: 2, lg: 3 }} gap={4} mb={6}>
        <MeterCard
          label="Coin In"
          value={egmState.coinIn.toLocaleString()}
          helpText="Total credits wagered"
        />
        <MeterCard
          label="Coin Out"
          value={egmState.coinOut.toLocaleString()}
          helpText="Total credits paid out"
        />
        <MeterCard
          label="Jackpot Total"
          value={egmState.jackpotTotal.toLocaleString()}
          helpText="Cumulative jackpot credits"
        />
      </SimpleGrid>

      {/* Last exception */}
      <Box
        bg="gray.800"
        borderRadius="lg"
        p={4}
        border="1px solid"
        borderColor="gray.700"
      >
        <Text fontSize="xs" color="gray.400" textTransform="uppercase" letterSpacing="wider" mb={2}>
          Last Exception
        </Text>
        {egmState.lastException != null ? (
          <Flex align="center" gap={3}>
            <Text
              fontFamily="mono"
              fontSize="xl"
              color="yellow.300"
              fontWeight="bold"
            >
              0x{egmState.lastException.toString(16).padStart(2, "0").toUpperCase()}
            </Text>
            <Text color="gray.200" fontSize="sm">
              {egmState.lastExceptionDesc ?? "Unknown"}
            </Text>
          </Flex>
        ) : (
          <Text color="gray.600" fontSize="sm" fontStyle="italic">
            No exception received yet
          </Text>
        )}
      </Box>
    </Box>
  );
}
