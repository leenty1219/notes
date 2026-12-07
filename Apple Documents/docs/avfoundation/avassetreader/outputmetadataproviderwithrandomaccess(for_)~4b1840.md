---
title: "outputMetadataProviderWithRandomAccess(for:)"
path: /documentation/avfoundation/avassetreader/outputmetadataproviderwithrandomaccess(for:)
url: https://developer.apple.com/documentation/avfoundation/avassetreader/outputmetadataproviderwithrandomaccess(for:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# outputMetadataProviderWithRandomAccess(for:)

*Instance Method*

Attaches the output to the reader and returns a tuple with an output provider for timed metadata groups buffers, and an associated random access controller.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func outputMetadataProviderWithRandomAccess(for output: AVAssetReaderTrackOutput) -> sending (AVAssetReaderOutput.Provider<AVTimedMetadataGroup>, AVAssetReaderOutput.RandomAccessController)
```

## Parameters

- `output`: The output to be attached to the reader.

## Return Value

A tuple with an output provider for reading timed metadata groups, and an associated random access controller.

## See Also

### Accessing output providers

- [`outputProvider(for:)`](outputprovider(for_)~9c2492.md) — Attaches the output to the reader and returns an output provider for reading sample buffers.
- [`outputProviderWithRandomAccess(for:)`](outputproviderwithrandomaccess(for_)~aaf8fb.md) — Attaches the output to the reader and returns a tuple with an output provider for reading sample buffers, and an associated random access controller.
- [`outputCaptionProvider(for:validationDelegate:)`](outputcaptionprovider(for_validationdelegate_)~ad67d1.md) — Attaches the output to the reader and returns an output provider for reading caption groups.
- [`outputCaptionProviderWithRandomAccess(for:validationDelegate:)`](outputcaptionproviderwithrandomaccess(for_validationdelegate_)~8d136a.md) — Attaches the output to the reader and returns a tuple with an output provider for reading caption groups, and an associated random access controller.
- [`outputMetadataProvider(for:)`](outputmetadataprovider(for_)~b0a784.md) — Attaches the output to the reader and returns an output provider for reading timed metadata groups.
