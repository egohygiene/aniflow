require "json"
require "digest"
require "open3"

# Source recipe only. Native Homebrew/media qualification remains pending.
class AniflowFfmpegAT801 < Formula
  desc "Pinned FFmpeg 8.0.1 source build for Aniflow video and finite finishing"
  homepage "https://ffmpeg.org/"
  url "https://github.com/FFmpeg/FFmpeg.git",
      revision: "894da5ca7d742e4429ffb2af534fcda0103ef593"
  version "8.0.1"
  license "GPL-2.0-or-later"
  keg_only :versioned_formula
  depends_on :macos
  depends_on "pkgconf" => :build
  depends_on "nasm" => :build
  depends_on "autoconf" => :build
  depends_on "automake" => :build
  depends_on "libtool" => :build
  depends_on "meson" => :build
  depends_on "ninja" => :build
  uses_from_macos "zlib"

  resource "x264" do
    url "https://github.com/mirror/x264.git",
        revision: "31e19f92f00c7003fa115047ce50978bc98c3a0d"
  end
  resource "zimg" do
    url "https://github.com/sekrit-twc/zimg.git", revision: "f819b14e8f39d1282400b0d9543e8ef73c1b2bbd"
  end
  resource "freetype" do
    url "https://github.com/freetype/freetype.git", revision: "42608f77f20749dd6ddc9e0536788eaad70ea4b5"
  end
  resource "harfbuzz" do
    url "https://github.com/harfbuzz/harfbuzz.git", revision: "33a3f8de60dcad7535f14f07d6710144548853ac"
  end

  def retain_notices(name)
    paths = Dir.glob(["**/COPYING*", "**/LICENSE*", "**/FTL.TXT", "**/GPLv2.TXT"])
    paths.select { |file| File.file?(file) }.sort.each do |file|
      target = pkgshare/"licenses"/name/File.dirname(file)
      target.install file
    end
  end

  def install
    vendor = buildpath/"aniflow-libraries"
    ENV["PKG_CONFIG_PATH"] = (vendor/"lib/pkgconfig").to_s
    ENV["PKG_CONFIG_LIBDIR"] = (vendor/"lib/pkgconfig").to_s
    resource("x264").stage do
      system "./configure", "--prefix=#{vendor}", "--enable-static", "--enable-pic",
             "--disable-cli", "--disable-opencl", "--bit-depth=8", "--chroma-format=all"
      system "make"
      system "make", "install"
      retain_notices "x264"
    end
    resource("zimg").stage do
      system "./autogen.sh"
      system "./configure", "--prefix=#{vendor}", "--enable-static", "--disable-shared",
             "--disable-testapp", "--disable-example", "--disable-unit-test"
      system "make"
      system "make", "install"
      retain_notices "zimg"
    end
    # FreeType's GPL-2.0-or-later option is selected, compatible with this GPL
    # FFmpeg/x264 build. FTL is retained as an alternative notice, not selected.
    # Logging/WOFF/bitmap extras are outside the finite supplied-font profile.
    resource("freetype").stage do
      system "meson", "setup", "build", "--prefix=#{vendor}", "--libdir=lib",
             "--default-library=static", "--buildtype=release", "--wrap-mode=nofallback",
             "-Dauto_features=disabled", "-Dbrotli=disabled", "-Dbzip2=disabled",
             "-Dharfbuzz=disabled", "-Dpng=disabled", "-Dzlib=none", "-Dtests=disabled"
      system "meson", "compile", "-C", "build"
      system "meson", "install", "-C", "build"
      retain_notices "freetype"
    end
    resource("harfbuzz").stage do
      system "meson", "setup", "build", "--prefix=#{vendor}", "--libdir=lib",
             "--default-library=static", "--buildtype=release", "--wrap-mode=nofallback",
             "-Dauto_features=disabled", "-Dfreetype=enabled", "-Dglib=disabled",
             "-Dgobject=disabled", "-Dcairo=disabled", "-Dicu=disabled",
             "-Dtests=disabled", "-Ddocs=disabled", "-Dutilities=disabled"
      system "meson", "compile", "-C", "build"
      system "meson", "install", "-C", "build"
      retain_notices "harfbuzz"
    end
    (buildpath/"VERSION").write "8.0.1\n"
    system "./configure", "--prefix=#{prefix}", "--disable-autodetect",
           "--disable-shared", "--enable-static", "--disable-debug", "--disable-doc",
           "--disable-network", "--enable-gpl", "--enable-libx264", "--enable-zlib",
           "--enable-libfreetype", "--enable-libharfbuzz", "--enable-libzimg",
           "--pkg-config-flags=--static",
           "--extra-cflags=-I#{vendor}/include", "--extra-ldflags=-L#{vendor}/lib"
    system "make"
    system "make", "install"
    retain_notices "ffmpeg"
    tools = %w[ffmpeg ffprobe].map do |tool|
      file = bin/tool
      stdout, stderr, status = Open3.capture3(file.to_s, "-version")
      raise "#{tool} exact version observation failed" unless status.success? &&
        stdout.lines.first.to_s.split.take(3) == [tool, "version", "8.0.1"]
      { role: tool, sha256: Digest::SHA256.file(file).hexdigest,
        byte_count: file.size, observed_version: "8.0.1", version_stderr_bytes: stderr.bytesize }
    end
    filters, _stderr, status = Open3.capture3((bin/"ffmpeg").to_s, "-hide_banner", "-filters")
    names = filters.lines.map { |line| line.split[1] }.compact
    required = %w[drawtext zscale overlay scale format]
    raise "selected finishing filter inventory unavailable" unless status.success? && (required - names).empty?
    (pkgshare/"source-build.json").write JSON.pretty_generate({
      schema: "aniflow.ffmpeg-local-source-build/v2", ffmpeg_version: "8.0.1",
      ffmpeg_tag_object: "d22ecc4f6f3fca77b3e71b18641ceddb25973e97",
      ffmpeg_source_revision: "894da5ca7d742e4429ffb2af534fcda0103ef593",
      x264_source_revision: "31e19f92f00c7003fa115047ce50978bc98c3a0d",
      zimg_source_revision: "f819b14e8f39d1282400b0d9543e8ef73c1b2bbd",
      freetype_source_revision: "42608f77f20749dd6ddc9e0536788eaad70ea4b5",
      harfbuzz_source_revision: "33a3f8de60dcad7535f14f07d6710144548853ac",
      freetype_license_selection: "GPL-2.0-or-later",
      license_profile: "GPL-2.0-or-later plus retained dependency notices",
      formula_sha256: Digest::SHA256.file(__FILE__).hexdigest,
      tools: tools, declared_finishing_filters: required,
      filter_names_observed: true, native_media_qualified: false,
      bit_identical_build_claimed: false, published_release: false,
      system_build_inputs_fully_fingerprinted: false
    }) + "\n"
  end

  test do
    %w[ffmpeg ffprobe].each do |tool|
      stdout, _stderr, status = Open3.capture3((bin/tool).to_s, "-version")
      assert status.success?
      assert_equal [tool, "version", "8.0.1"], stdout.lines.first.to_s.split.take(3)
    end
  end
end
