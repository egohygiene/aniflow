require "json"
require "digest"
require "open3"

# Source-only companion formula. Native build/Homebrew qualification is pending.
class AniflowFfmpegAT801 < Formula
  desc "Pinned FFmpeg 8.0.1 source build for the Aniflow core video profile"
  homepage "https://ffmpeg.org/"
  url "https://github.com/FFmpeg/FFmpeg.git",
      revision: "894da5ca7d742e4429ffb2af534fcda0103ef593"
  version "8.0.1"
  license "GPL-2.0-or-later"
  keg_only :versioned_formula
  depends_on :macos
  depends_on "pkgconf" => :build
  depends_on "nasm" => :build
  uses_from_macos "zlib"

  resource "x264" do
    url "https://github.com/mirror/x264.git",
        revision: "31e19f92f00c7003fa115047ce50978bc98c3a0d"
  end

  def install
    # No ambient optional codecs or unpinned x264 package are selected.
    vendor = buildpath/"aniflow-x264"
    resource("x264").stage do
      system "./configure", "--prefix=#{vendor}", "--enable-static", "--enable-pic",
             "--disable-cli", "--disable-opencl", "--bit-depth=8", "--chroma-format=all"
      system "make"
      system "make", "install"
      (pkgshare/"licenses/x264").install "COPYING"
    end
    ENV["PKG_CONFIG_PATH"] = (vendor/"lib/pkgconfig").to_s
    ENV["PKG_CONFIG_LIBDIR"] = (vendor/"lib/pkgconfig").to_s
    # FFmpeg's official release-version mechanism. The source pin is the exact
    # n8.0.1 commit; no different checkout may be relabeled by this recipe.
    (buildpath/"VERSION").write "8.0.1\n"
    system "./configure", "--prefix=#{prefix}", "--disable-autodetect",
           "--disable-shared", "--enable-static", "--disable-debug", "--disable-doc",
           "--disable-network", "--enable-gpl", "--enable-libx264", "--enable-zlib",
           "--pkg-config-flags=--static",
           "--extra-cflags=-I#{vendor}/include", "--extra-ldflags=-L#{vendor}/lib"
    system "make"
    system "make", "install"
    (pkgshare/"licenses/ffmpeg").install "LICENSE.md", *Dir["COPYING*"]
    # Local observed outputs, not a published or authenticated release receipt.
    tools = %w[ffmpeg ffprobe].map do |tool|
      file = bin/tool
      stdout, stderr, status = Open3.capture3(file.to_s, "-version")
      raise "#{tool} exact version observation failed" unless status.success? &&
        stdout.lines.first.to_s.split.take(3) == [tool, "version", "8.0.1"]
      { role: tool, sha256: Digest::SHA256.file(file).hexdigest,
        byte_count: file.size, observed_version: "8.0.1",
        version_stderr_bytes: stderr.bytesize }
    end
    (pkgshare/"source-build.json").write JSON.pretty_generate({
      schema: "aniflow.ffmpeg-local-source-build/v1",
      ffmpeg_version: "8.0.1",
      ffmpeg_tag_object: "d22ecc4f6f3fca77b3e71b18641ceddb25973e97",
      ffmpeg_source_revision: "894da5ca7d742e4429ffb2af534fcda0103ef593",
      x264_source_revision: "31e19f92f00c7003fa115047ce50978bc98c3a0d",
      license_profile: "GPL-2.0-or-later",
      formula_sha256: Digest::SHA256.file(__FILE__).hexdigest,
      tools: tools, native_media_qualified: false,
      bit_identical_build_claimed: false, published_release: false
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
