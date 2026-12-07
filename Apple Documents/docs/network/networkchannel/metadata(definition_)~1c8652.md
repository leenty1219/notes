---
title: "metadata(definition:)"
path: /documentation/network/networkchannel/metadata(definition:)
url: https://developer.apple.com/documentation/network/networkchannel/metadata(definition:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# metadata(definition:)

*Instance Method*

Access connection-wide protocol metadata on the connection. This allows access to state for protocols like TCP and TLS that have long-term state.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func metadata(definition: NWProtocolDefinition) -> NWProtocolMetadata?
```
