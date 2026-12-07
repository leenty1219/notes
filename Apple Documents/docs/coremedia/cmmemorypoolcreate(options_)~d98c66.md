---
title: "CMMemoryPoolCreate(options:)"
path: /documentation/coremedia/cmmemorypoolcreate(options:)
url: https://developer.apple.com/documentation/coremedia/cmmemorypoolcreate(options:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMemoryPoolCreate(options:)

*Function*

Creates a memory pool.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMemoryPoolCreate(options: CFDictionary?) -> CMMemoryPool
```

## Parameters

- `options`: A dictionary that defines the age-out period for the pool.

## Return Value

A new memory pool.

## Topics

### Creation Options

- [`kCMMemoryPoolOption_AgeOutPeriod`](kcmmemorypooloption_ageoutperiod.md) — The period of time before the pool recycles its memory.
