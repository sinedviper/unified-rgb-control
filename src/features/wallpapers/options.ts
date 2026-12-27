import { named } from './Filters';

export const SORTS = [
  { value: 'best', label: 'Best match' },
  { value: 'popular', label: 'Most popular' },
  { value: 'newest', label: 'Newest' },
];

export const CATEGORIES = [
  { value: '', label: 'All categories' },
  { value: 'general', label: 'General' },
  { value: 'anime', label: 'Anime' },
  { value: 'people', label: 'People' },
];
// Popular tags of Wallhaven, which has only the three categories above.
export const TOPICS = named('All topics', [
  'Abstract',
  'Animals',
  'Cars',
  'Cats',
  'City',
  'Cyberpunk',
  'Dark',
  'Digital art',
  'Fantasy art',
  'Flowers',
  'Forest',
  'Landscape',
  'Minimalism',
  'Motorcycle',
  'Mountains',
  'Movies',
  'Nature',
  'Night',
  'Pixel art',
  'Samurai',
  'Science fiction',
  'Sea',
  'Space',
  'Sunset',
  'Technology',
  'Video games',
  'Winter',
]);

// Tags of the Workshop of Wallpaper Engine.
export const GENRES = named('All genres', [
  'Abstract',
  'Animal',
  'Anime',
  'Cartoon',
  'CGI',
  'Cyberpunk',
  'Fantasy',
  'Game',
  'Girls',
  'Guys',
  'Landscape',
  'Medieval',
  'Memes',
  'MMD',
  'Music',
  'Nature',
  'Pixel art',
  'Relaxing',
  'Retro',
  'Sci-Fi',
  'Sports',
  'Technology',
  'Television',
  'Vehicle',
]);
