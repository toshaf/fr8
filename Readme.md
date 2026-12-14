# fr8

A protocol framework for data transmission and storage.

Each blob is prefixed with an eight (sixteen) byte header, the first eight:

    p r o t x y s z

- `prot`  : indicates protocol family (4 bytes); contextual - no global registry
- `x`,`y` : discriminator values, use together as `xy` or separately as `x.y` for message versioning, subcategories etc.
- `sz`    : big-endian `u16` size, excludes header, special value `0xffff` indicates actual size follows as big-endian `u64`
