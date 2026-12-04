---
title: "CMSimpleQueueGetFullness"
path: /documentation/coremedia/cmsimplequeuegetfullness
url: https://developer.apple.com/documentation/coremedia/cmsimplequeuegetfullness
kind: macro
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CMSimpleQueueGetFullness

*Macro*

A convenience macro that returns a queue’s fullness as a percentage of its capacity.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define CMSimpleQueueGetFullness(queue)
```

## Return Value

- Returns `0.0` if the queue is empty.

## Overview

- Returns `0.5` if the queue is half full.
- Returns `1.0` if the queue is full.
- Returns `0.0` if there is an error (for example, if the queue is `NULL`).

## See Also

### Inspecting Queues

- [`CMSimpleQueueGetHead(_:)`](cmsimplequeuegethead(__)~9586d2.md) — Returns the element at the head of the queue.
- [`CMSimpleQueueGetCapacity(_:)`](cmsimplequeuegetcapacity(__)~e2fe87.md) — Returns the number of elements that the queue can hold.
- [`CMSimpleQueueGetCount(_:)`](cmsimplequeuegetcount(__)~5ae5cd.md) — Returns the number of elements currently in the queue.
