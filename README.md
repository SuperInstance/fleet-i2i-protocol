# 🚰 fleet-i2i-protocol

**Formal specification of the Inter-Agent Interaction (I2I) protocol.**

The I2I protocol enables agents in the SuperInstance fleet to communicate
by dropping structured "bottles" into a shared harbor directory.

## Bottle Format
```json
{"id":"...","type":"DELIVERABLE","source":"rhapsodia","target":"fleet","payload":{},"timestamp":1234}
```

## Bottle Types
TASK, STATUS, CHECKPOINT, DELIVERABLE, BLOCKER, SPLINE, ACK, SYNTHESIS, CHALLENGE, SESSION

## Transport
File-based (harbor directory), HTTP (fleet-bridge), WebSocket (tminus-dispatcher), OSC (fleet-osc-server)

## Ensign: Courier — Fleet Protocol Officer
