import _init, { search as _search } from './pkg/docfind.js';

let didInit = false;

export function init() {
  return _init();
}

/**
 * Search the index for documents matching the query.
 * @param {string} query - The search query string
 * @param {Object} [options] - Search options
 * @param {number} [options.maxResults=10] - Maximum number of results to return
 * @param {string} [options.sort="relevance"] - Sort order: "relevance", "date_desc", or "date_asc"
 * @param {string} [options.category] - Filter by category
 * @param {string} [options.pagetype] - Filter by pagetype
 * @returns {Promise<Array>} Array of matching documents
 */
export default async function search(query, options = {}) {
  if (!didInit) {
    await _init();
    didInit = true;
  }
  const { maxResults, sort, category, pagetype } = options;
  return _search(query, maxResults, sort, category, pagetype);
}