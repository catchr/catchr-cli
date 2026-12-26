"""Assemble the tap formula from tested native archives."""
import hashlib
from pathlib import Path
import sys


def formula(version, folder):
    def source(host):
        filename = f'catchr-{version}-{host}.tar.gz'
        digest = hashlib.sha256((folder / filename).read_bytes()).hexdigest()
        if (folder / (filename + '.sha256')).read_text().strip() != f'{digest}  {filename}':
            raise ValueError(f'Checksum mismatch for {filename}')
        return (f'url "https://github.com/catchr/catchr-cli/releases/download/v{version}/{filename}"\n'
                f'    sha256 "{digest}"')

    return f'''class Catchr < Formula
  desc "Query marketing data with the Catchr API"
  homepage "https://docs.catchr.io/api/"
  version "{version}"
  license "MIT"

  on_macos do
    depends_on arch: :arm64
    {source("aarch64-apple-darwin")}
  end

  on_linux do
    depends_on arch: :x86_64
    {source("x86_64-unknown-linux-gnu")}
  end

  def install
    bin.install "catchr"
  end

  test do
    assert_equal "catchr-cli #{{version}}", shell_output("#{{bin}}/catchr --version").strip
  end
end
'''


if __name__ == '__main__':
    folder = Path(sys.argv[1])
    version = Path(__file__).with_name('VERSION').read_text().strip()
    path = folder / 'catchr.rb'
    path.write_text(formula(version, folder))
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    (folder / 'catchr.rb.sha256').write_text(f'{digest}  catchr.rb\n')
