---
title: "initWithDisplayName:identifier:extendedLanguageTag:"
path: /documentation/avkit/avinterfacemediaselectionoptionsource/initwithdisplayname:identifier:extendedlanguagetag:
url: https://developer.apple.com/documentation/avkit/avinterfacemediaselectionoptionsource/initwithdisplayname:identifier:extendedlanguagetag:
kind: method
module: AVKit
---

# initWithDisplayName:identifier:extendedLanguageTag:

*Instance Method*

Initializes a new media selection option with the specified attributes.

```occ
- (instancetype) initWithDisplayName:(NSString *) displayName identifier:(NSString *) identifier extendedLanguageTag:(NSString *) extendedLanguageTag;
```

## Parameters

- `displayName`: Human-readable name displayed in user interfaces.
- `identifier`: Unique system identifier for programmatic selection.
- `extendedLanguageTag`: IETF BCP 47 language identifier, or nil for language-neutral content.
