# Wiz Inter for the desktop apps

`wiz-inter.ttf` is the app copy of the websites' Inter 4.1 font, so app text matches the product sites. It is built from the same unmodified `InterVariable.woff2` that the sites serve as `presentation/fonts/wiz-inter.woff2`. Inter is licensed under the SIL Open Font License 1.1, which accompanies it in [Inter-LICENSE.txt](Inter-LICENSE.txt). The license declares no Reserved Font Name. The apps register the font in egui as "Wiz Inter", the family name the sites use.

[build.py](build.py) makes the app copy with fontTools:

1. Decode the WOFF2 to TrueType.
2. Pin the optical-size axis at 14 (text sizes) and limit the weight axis to 400–750, the weights the apps use.
3. Keep Basic Latin, Latin-1, Latin Extended-A, general punctuation, the euro sign, arrows and common key symbols, with kerning only.

egui falls back to its bundled fonts for any other character.

```sh
python -m pip install fonttools brotli
python crates/wiz-ui/fonts/build.py presentation/fonts/wiz-inter.woff2 crates/wiz-ui/fonts/wiz-inter.ttf
```

| File | SHA-256 |
| --- | --- |
| `presentation/fonts/wiz-inter.woff2` input | `693b77d4f32ee9b8bfc995589b5fad5e99adf2832738661f5402f9978429a8e3` |
| `wiz-inter.ttf` output (fontTools 4.69.1) | `fe340389a62519cf351c50ded7252ff3d89e55c6e97eeca9fe931402b6203b73` |
