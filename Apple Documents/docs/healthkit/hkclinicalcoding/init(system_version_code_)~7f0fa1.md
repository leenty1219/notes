---
title: "init(system:version:code:)"
path: /documentation/healthkit/hkclinicalcoding/init(system:version:code:)
url: https://developer.apple.com/documentation/healthkit/hkclinicalcoding/init(system:version:code:)
kind: init
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(system:version:code:)

*Initializer*

Creates a clinical coding with the specified system, version, and code.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(system: String, version: String?, code: String)
```

## Parameters

- `system`: The string that identifies the coding system, typically a HL7 URL.
- `version`: The version of the system, if applicable.
- `code`: The clinical code string that represents the medical concept.

## Discussion

Use when you need to explicitly construct a coding object to associate a HealthKit concept with a standardized medical code.
