// The firmware's own UI fonts (Latin letters, Vietnamese included) for the desktop preview: an app's SMALL, BODY and TITLE
// are Ubuntu 10, 12 and 12. The preview target has no bold, so TITLE, which this app always
// draws bold, is the bold face.
#pragma once
#include <FreeInkUIFont.h>
#include <builtinFonts/ubuntu_10_regular.h>
#include <builtinFonts/ubuntu_12_bold.h>
#include <builtinFonts/ubuntu_12_regular.h>

#include <cassert>
#include <vector>

struct X3Font {
  static constexpr uint32_t FIRST = 32, LAST = 0x1EFF;
  std::vector<uint8_t> bitmap;  // just these letters: a FontGlyph's offset is 16 bits
  std::vector<freeink::ui::FontGlyph> glyphs{LAST - FIRST + 1};
  freeink::ui::BitmapFont font;
  explicit X3Font(const EpdFontData& d) {
    for (uint32_t cp = FIRST; cp <= LAST; ++cp) {
      if (cp > 0x1B0 && cp < 0x1EA0) continue;
      const EpdGlyph* g = nullptr;
      for (uint32_t i = 0; i < d.intervalCount && !g; ++i)
        if (cp >= d.intervals[i].first && cp <= d.intervals[i].last)
          g = &d.glyph[d.intervals[i].offset + cp - d.intervals[i].first];
      if (!g) continue;
      assert(bitmap.size() <= UINT16_MAX);
      glyphs[cp - FIRST] = {static_cast<uint16_t>(bitmap.size()), g->width, g->height,
                            static_cast<uint8_t>(fp4::toPixel(g->advanceX)),
                            static_cast<int8_t>(g->left), static_cast<int8_t>(-g->top)};
      const uint8_t* b = d.bitmap + g->dataOffset;
      bitmap.insert(bitmap.end(), b, b + (g->width * g->height + 7) / 8);
    }
    font = {bitmap.data(), glyphs.data(), FIRST, LAST, d.advanceY, static_cast<uint8_t>(d.ascender), 30, 30, 1};
  }
};
inline X3Font x3Small(ubuntu_10_regular), x3Body(ubuntu_12_regular), x3Title(ubuntu_12_bold);
