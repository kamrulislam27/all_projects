<?php
/**
 * Default page template.
 * When a page's content is built with Elementor, Elementor hooks into
 * the_content() automatically and this template will render it correctly
 * with the theme's header/footer (nav, footer columns, all enqueued assets).
 */
get_header();
while ( have_posts() ) : the_post();
	the_content();
endwhile;
get_footer();
