"""Publish the repository's capitalized Index.md at the site root."""

from mkdocs.structure.files import File


def on_files(files, config):
    home = files.get_file_from_path("Index.md")
    files.remove(home)
    files.append(File.generated(config, "index.md", content=home.content_string))
