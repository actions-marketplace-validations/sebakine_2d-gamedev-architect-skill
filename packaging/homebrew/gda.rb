class Gda < Formula
  desc "Game project diagnostics, architecture checks, MCP server, and frame pacing for GameDev Architect"
  homepage "https://sebakine.github.io/2d-gamedev-architect-skill/"
  url "https://github.com/sebakine/2d-gamedev-architect-skill/archive/refs/tags/v1.1.0.tar.gz"
  license "MIT"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: ".")
  end

  test do
    assert_match "gda 1.1.0", shell_output("#{bin}/gda --version")
  end
end
