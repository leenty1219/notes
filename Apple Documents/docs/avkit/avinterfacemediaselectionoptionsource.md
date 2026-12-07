---
title: "AVInterfaceMediaSelectionOptionSource"
path: /documentation/avkit/avinterfacemediaselectionoptionsource
url: https://developer.apple.com/documentation/avkit/avinterfacemediaselectionoptionsource
kind: class
module: AVKit
---

# AVInterfaceMediaSelectionOptionSource

*Class*

Represents a media selection option for audio tracks or subtitle tracks.

```occ
@interface AVInterfaceMediaSelectionOptionSource : NSObject
```

## Overview

This class represents individual media options (such as audio tracks or subtitle tracks) that can be selected by the user in media playback interfaces. Each option provides display information and metadata for user selection.

## Topics

### Instance Properties

- [`displayName`](avinterfacemediaselectionoptionsource/displayname.md) — Human-readable name for this media option displayed in user interfaces (e.g., “English”, “Spanish (Latin America)”, “Director’s Commentary”).
- [`extendedLanguageTag`](avinterfacemediaselectionoptionsource/extendedlanguagetag.md) — IETF BCP 47 language identifier (e.g., “en-US”, “es-419”, “zh-Hans-CN”) indicating the primary language and locale of this option. This standardized tag provides detailed language information including region, script, and variants. May b...
- [`identifier`](avinterfacemediaselectionoptionsource/identifier.md) — Unique system identifier for this media option, used for programmatic selection and persistence across sessions.

### Instance Methods

- [`initWithDisplayName:identifier:extendedLanguageTag:`](avinterfacemediaselectionoptionsource/initwithdisplayname_identifier_extendedlanguagetag_~dbf0e5.md) — Initializes a new media selection option with the specified attributes.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
