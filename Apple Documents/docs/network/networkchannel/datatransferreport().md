---
title: "dataTransferReport()"
path: /documentation/network/networkchannel/datatransferreport()
url: https://developer.apple.com/documentation/network/networkchannel/datatransferreport()
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# dataTransferReport()

*Instance Method*

Start a data transfer report on a connection. The report begins capturing data when the connection moves to the .ready state, or when the report is created (whichever occurs last). This method will start the connection if it isn’t already started.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func dataTransferReport() async throws -> NWConnection.DataTransferReport
```
