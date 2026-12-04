---
title: "wifiAware(_:active:)"
path: /documentation/network/browserprovider/wifiaware(_:active:)
url: https://developer.apple.com/documentation/network/browserprovider/wifiaware(_:active:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+"
---

# wifiAware(_:active:)

*Type Method*

Setup a `NetworkBrowser` to subscribe to Wi-Fi Aware services on selected, paired devices.

**Availability:** iOS 26.0+, iPadOS 26.0+

```swift
static func wifiAware(_ action: WASubscriberBrowser.Action, active requestedDuration: Duration? = nil) -> Self
```

## Parameters

- `action`: The specific Wi-Fi Aware operation to perform, and the service & devices to perform it on.
- `requestedDuration`: Optional duration requested to keep the `NetworkBrowser` subscribing. The default value of `nil` instructs the system to stay active for long enough to guarantee the action completes with all nearby target devices.

## Return Value

A new `BrowserProvider` containing the `.wifiAware()` instruction that will configure a `NetworkBrowser` as a Wi-Fi Aware subscriber.

## Discussion

Example:

```swift
NetworkBrowser(for: .wifiAware(.connecting(to:.selected(devices), from:service)) )
```
