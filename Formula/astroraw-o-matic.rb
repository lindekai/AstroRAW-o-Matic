class AstrorawOMatic < Formula
  desc "Mostly harmless RAW conversion // DSLR RAW to FITS for astrophotography"
  homepage "https://github.com/lindekai/AstroRAW-o-Matic"
  url "https://github.com/lindekai/AstroRAW-o-Matic/archive/refs/tags/v0.4.1.tar.gz"
  sha256 "74141b625a229618251759c3e43acc4f74d75eecd69f48ca47b6a56a369c97bd"
  license "MIT"
  head "https://github.com/lindekai/AstroRAW-o-Matic.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "crates/astroraw-cli")
  end

  def caveats
    <<~EOS
      AstroRAW-o-Matic // Mostly harmless RAW conversion

      Quick start:
        astroraw-o-matic inspect image.CR2
        astroraw-o-matic convert ./RAW --output ./FITS --metadata session.json

      Alias (optional):
        echo "alias arom='astroraw-o-matic'" >> ~/.zshrc

      Community: Dark Matters Discord — https://discord.gg/mvgC6aXY
    EOS
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/astroraw-o-matic --version")
  end
end
