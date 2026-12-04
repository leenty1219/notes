---
title: "Memory Allocation Options"
path: /documentation/foundation/1539826-memory-allocation-options
url: https://developer.apple.com/documentation/foundation/1539826-memory-allocation-options
kind: collectionGroup
module: Foundation
---

# Memory Allocation Options

*API Collection*

Constants used to control behavior when allocating or reallocating collectible memory.

## Overview

These constants are used as components in a bitfield to specify the behavior of [`NSAllocateCollectable`](nsallocatecollectable.md) and [`NSReallocateCollectable`](nsreallocatecollectable.md).

## Topics

### Constants

- [`NSScannedOption`](nsscannedoption.md) — Specifies allocation of scanned memory.
- [`NSCollectorDisabledOption`](nscollectordisabledoption.md) — Specifies that the block is retained, and therefore ineligible for collection. Specifying this option is equivalent to invoking [`disableCollectorForPointer:`](nsgarbagecollector/disablecollectorforpointer_~2698c1.md) with the returned b...

## See Also

### Legacy


