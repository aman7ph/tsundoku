-- A saved link can carry a preview: the page's own image and the site's icon.
ALTER TABLE resources
    ADD COLUMN image_url TEXT,
    ADD COLUMN icon_url  TEXT;