<?php
/**
 * Fallback template — required by WordPress for every theme.
 * Pages use page.php or one of the template-*.php files; this file only
 * runs for content types that don't match those (e.g. search results,
 * archives) so it stays simple but still uses the theme's header/footer.
 */
get_header();

if ( have_posts() ) :
	while ( have_posts() ) : the_post();
		?>
		<div class="padding-100px">
			<h1><?php the_title(); ?></h1>
			<?php the_content(); ?>
		</div>
		<?php
	endwhile;
else :
	?>
	<div class="padding-100px text-center">
		<p><?php esc_html_e( 'Nothing found.', 'tred' ); ?></p>
	</div>
	<?php
endif;

get_footer();
